#!/usr/bin/env python3
"""
GTA VI Türkçe Yama — Konsol Ekran Yakalama Canlı Çeviri Sistemi (PS5 / Xbox Series X|S)

Çalışma mantığı:
  1. PS Remote Play, Xbox Remote Play, OBS veya HDMI Capture Card penceresindeki
     seçili altyazı / menü bölgesini yakalar.
  2. Windows 10/11 yerleşik çevrimdışı OCR motoru (Windows.Media.Ocr) ile İngilizce
     metni ~30-50 ms içinde okur (sıfır pip paketi, sıfır harici kurulum).
  3. Okunan satırı 64-bit FNV-1a hash ile yerel `gta6_tr.trbin` (veya `gta6_tr.dll`
     içine gömülü TRB1 paketi — 450.157+ benzersiz satır) üzerinden 0 ms'de eşleştirir.
  4. Türkçe çeviriyi konsol penceresinin üzerine yarı saydam, tıklama geçirgen
     (click-through) canlı altyazı katmanı olarak çizer.

Telif notu: Sözlük yalnızca 64-bit FNV-1a hash -> Türkçe UTF-8 eşleşmesi içerir;
hiçbir telifli İngilizce oyun metni barındırmaz.
"""

from __future__ import annotations

import argparse
import ctypes
import json
import os
import queue
import re
import struct
import subprocess
import sys
import threading
import time
import urllib.parse
import urllib.request
from collections import OrderedDict
from pathlib import Path
from typing import Optional

APP_VERSION = "1.2.0"
FNV1A_OFFSET = 0xCBF29CE484222325
FNV1A_PRIME = 0x100000001B3
FNV1A_MASK = 0xFFFFFFFFFFFFFFFF

SPEAKER_RX = re.compile(r"^([A-Za-z0-9 .'\-]{2,24}:)\s+(.+)$")
OCR_IL_FIXES = (
    (re.compile(r"\bl'm\b"), "I'm"),
    (re.compile(r"\bl'll\b"), "I'll"),
    (re.compile(r"\bl've\b"), "I've"),
    (re.compile(r"\bl'd\b"), "I'd"),
    (re.compile(r"(^|[\s\"'(\-])l([\s.,!?;:\-'])"), r"\1I\2"),
    (re.compile(r"\|"), "I"),
)


def fnv1a_64(data: bytes) -> int:
    h = FNV1A_OFFSET
    for b in data:
        h ^= b
        h = (h * FNV1A_PRIME) & FNV1A_MASK
    return h


def clean_ocr_text(text: str) -> str:
    t = text.strip()
    t = (
        t.replace("\u2019", "'")
        .replace("\u2018", "'")
        .replace("\u201c", '"')
        .replace("\u201d", '"')
        .replace("\u2014", "-")
        .replace("\u2013", "-")
    )
    t = re.sub(r"\s+", " ", t).strip()
    return t


def ocr_il_variants(text: str) -> list[str]:
    out = [text]
    fixed = text
    for rx, rep in OCR_IL_FIXES:
        fixed = rx.sub(rep, fixed)
    if fixed != text:
        out.append(fixed)
    return out


class TrbinDictionary:
    """Zero-copyright 64-bit FNV-1a hash -> Turkish UTF-8 dictionary loader."""

    def __init__(self) -> None:
        self.map: dict[int, str] = {}
        self.source_name: str = ""

    def load_auto(self, explicit_path: Optional[Path] = None) -> int:
        here = Path(__file__).resolve().parent
        candidates: list[Path] = []
        if explicit_path:
            candidates.append(explicit_path)
        candidates.extend(
            [
                here / "gta6_tr.trbin",
                here.parent / "release" / "gta6_tr.trbin",
                here / "gta6_tr.dll",
                here.parent / "release" / "gta6_tr.dll",
                here.parent / "target" / "release" / "gta6_tr.dll",
            ]
        )

        loaded = 0
        for cand in candidates:
            if not cand.is_file():
                continue
            if cand.suffix.lower() == ".trbin":
                loaded = self._load_trbin_bytes(cand.read_bytes())
                if loaded > 0:
                    self.source_name = cand.name
                    break
            elif cand.suffix.lower() in (".dll", ".asi"):
                blob = cand.read_bytes()
                trb_off = self._find_embedded_trb1(blob)
                if trb_off is not None:
                    loaded = self._load_trbin_bytes(blob[trb_off:])
                    if loaded > 0:
                        self.source_name = f"{cand.name} (gömülü TRB1)"
                        break

        # Optional custom_tr.json override (highest priority)
        for cpath in [here / "custom_tr.json", here.parent / "custom_tr.json"]:
            if cpath.is_file():
                try:
                    data = json.loads(cpath.read_text(encoding="utf-8-sig"))
                    if isinstance(data, dict):
                        for k, v in data.items():
                            if isinstance(k, str) and isinstance(v, str) and k and v:
                                self.map[fnv1a_64(k.encode("utf-8"))] = v
                except Exception:
                    pass

        return len(self.map)

    @staticmethod
    def _find_embedded_trb1(blob: bytes) -> Optional[int]:
        pos = 0
        while True:
            idx = blob.find(b"TRB1", pos)
            if idx < 0 or idx + 16 > len(blob):
                return None
            ver, count, flags = struct.unpack_from("<III", blob, idx + 4)
            if ver == 1 and 100 <= count <= 2_000_000 and flags == 0:
                return idx
            pos = idx + 4

    def _load_trbin_bytes(self, data: bytes) -> int:
        if len(data) < 16 or data[:4] != b"TRB1":
            return 0
        ver, count, _flags = struct.unpack_from("<III", data, 4)
        if ver != 1:
            return 0
        pos = 16
        d = self.map
        end = len(data)
        unpack = struct.unpack_from
        loaded = 0
        for _ in range(count):
            if pos + 12 > end:
                break
            h, slen = unpack("<QI", data, pos)
            pos += 12
            if pos + slen > end:
                break
            d[h] = data[pos : pos + slen].decode("utf-8", "replace")
            pos += slen
            loaded += 1
        return loaded

    def lookup_exact(self, text: str) -> Optional[str]:
        if not text:
            return None
        return self.map.get(fnv1a_64(text.encode("utf-8")))

    def lookup_smart(self, raw_text: str) -> Optional[str]:
        """Try clean FNV-1a lookup with speaker-prefix and minor OCR punctuation/case tolerances."""
        cleaned = clean_ocr_text(raw_text)
        if not cleaned:
            return None

        # 1. Direct & OCR I/l variants + punctuation/case tolerances
        candidates: list[str] = []
        for base in ocr_il_variants(cleaned):
            candidates.append(base)
            # Common punctuation tolerance (missing/extra trailing period or question/exclamation)
            stripped = base.rstrip(".,;: ")
            if stripped != base:
                candidates.append(stripped)
            if not base.endswith((".", "!", "?", "...")):
                candidates.append(base + ".")
                candidates.append(base + "!")
                candidates.append(base + "?")
            # Case variants for ALL-CAPS console UI headers / prompts
            if base.isupper() and len(base) <= 64:
                candidates.append(base.title())
                candidates.append(base.capitalize())
                candidates.append(base.lower())
            elif base.islower() and len(base) <= 64:
                candidates.append(base.capitalize())
                candidates.append(base.title())
                candidates.append(base.upper())
            else:
                candidates.append(base.upper())

        seen = set()
        for c in candidates:
            if c in seen:
                continue
            seen.add(c)
            hit = self.lookup_exact(c)
            if hit is not None:
                return hit

        # 2. Speaker prefix ("Jason: Almost there." -> "Jason: Neredeyse geldik.")
        m = SPEAKER_RX.match(cleaned)
        if m:
            speaker, body = m.group(1), m.group(2)
            tr_body = self.lookup_smart(body)
            if tr_body is not None:
                return f"{speaker} {tr_body}"

        return None

    def translate_ocr_lines(self, lines: list[str]) -> tuple[Optional[str], str]:
        """
        Translate OCR lines using the offline dictionary.
        Returns (translated_text_or_None, source_tag).
        """
        cleaned_lines = [clean_ocr_text(x) for x in lines if clean_ocr_text(x)]
        if not cleaned_lines:
            return None, "empty"

        # 1. Full joined subtitle (standard 1-3 line console dialogue subtitle)
        joined_space = " ".join(cleaned_lines)
        hit = self.lookup_smart(joined_space)
        if hit:
            return hit, "dict"

        if len(cleaned_lines) > 1:
            for sep in ("\n", "~n~"):
                hit = self.lookup_smart(sep.join(cleaned_lines))
                if hit:
                    return hit.replace("~n~", "\n"), "dict"

            # 2. Per-line lookup (for menus, HUD prompts, or 2 separate speakers on screen)
            per_line_out = []
            matched_any = False
            for ln in cleaned_lines:
                h = self.lookup_smart(ln)
                if h:
                    per_line_out.append(h)
                    matched_any = True
                else:
                    per_line_out.append(ln)
            if matched_any:
                return "\n".join(per_line_out), "dict-partial"

        return None, "miss"


class OnlineFallbackCache:
    """Optional opt-in fallback translator for noisy OCR frames not found in the exact hash table."""

    def __init__(self, max_size: int = 512) -> None:
        self._cache: OrderedDict[str, str] = OrderedDict()
        self._max_size = max_size

    def translate(self, text: str) -> Optional[str]:
        key = clean_ocr_text(text)
        if not key or len(key) < 2:
            return None
        if key in self._cache:
            self._cache.move_to_end(key)
            return self._cache[key]
        try:
            q = urllib.parse.quote(key)
            url = (
                "https://translate.googleapis.com/translate_a/single"
                f"?client=gtx&sl=en&tl=tr&dt=t&q={q}"
            )
            req = urllib.request.Request(url, headers={"User-Agent": "Mozilla/5.0"})
            with urllib.request.urlopen(req, timeout=2.5) as resp:
                payload = json.loads(resp.read().decode("utf-8", "replace"))
            parts = [seg[0] for seg in payload[0] if seg and seg[0]]
            tr = "".join(parts).strip()
            if tr:
                self._cache[key] = tr
                if len(self._cache) > self._max_size:
                    self._cache.popitem(last=False)
                return tr
        except Exception:
            return None
        return None


class WindowsOcrWorker:
    """Persistent background PowerShell WinRT OCR bridge (zero pip dependencies)."""

    def __init__(self, lang: str = "en-US") -> None:
        script = Path(__file__).resolve().parent / "ocr_worker.ps1"
        if not script.is_file():
            raise FileNotFoundError(f"OCR worker bulunamadı: {script}")

        creationflags = 0x08000000 if os.name == "nt" else 0  # CREATE_NO_WINDOW
        self.proc = subprocess.Popen(
            [
                "powershell.exe",
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
                str(script),
            ],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            encoding="utf-8",
            errors="replace",
            bufsize=1,
            creationflags=creationflags,
        )
        self._lock = threading.Lock()
        resp = self._call({"cmd": "init", "lang": lang})
        if not resp.get("ok"):
            raise RuntimeError(resp.get("error", "OCR başlatılamadı"))
        self.lang = resp.get("lang", lang)

    def _call(self, payload: dict) -> dict:
        with self._lock:
            assert self.proc.stdin and self.proc.stdout
            self.proc.stdin.write(json.dumps(payload, ensure_ascii=False) + "\n")
            self.proc.stdin.flush()
            line = self.proc.stdout.readline()
            if not line:
                err = self.proc.stderr.read() if self.proc.stderr else ""
                raise RuntimeError(f"OCR worker kapandı: {err.strip()}")
            return json.loads(line)

    def ocr_region(
        self, x: int, y: int, w: int, h: int, upscale: int = 2, force: bool = False
    ) -> dict:
        return self._call(
            {
                "cmd": "ocr_region",
                "x": int(x),
                "y": int(y),
                "w": int(w),
                "h": int(h),
                "upscale": int(upscale),
                "force": bool(force),
            }
        )

    def ocr_file(self, path: str, upscale: int = 2) -> dict:
        return self._call({"cmd": "ocr_file", "path": str(path), "upscale": int(upscale)})

    def reset_diff(self) -> None:
        try:
            self._call({"cmd": "reset_diff"})
        except Exception:
            pass

    def close(self) -> None:
        try:
            self._call({"cmd": "quit"})
        except Exception:
            pass
        try:
            self.proc.terminate()
        except Exception:
            pass


def enable_windows_dpi_awareness() -> None:
    if os.name != "nt":
        return
    try:
        ctypes.windll.user32.SetProcessDPIAware()
    except Exception:
        pass


def set_click_through(hwnd: int, enabled: bool) -> None:
    if os.name != "nt" or not hwnd:
        return
    GWL_EXSTYLE = -20
    WS_EX_LAYERED = 0x00080000
    WS_EX_TRANSPARENT = 0x00000020
    user32 = ctypes.windll.user32
    style = user32.GetWindowLongW(hwnd, GWL_EXSTYLE)
    if enabled:
        style |= WS_EX_LAYERED | WS_EX_TRANSPARENT
    else:
        style = (style | WS_EX_LAYERED) & ~WS_EX_TRANSPARENT
    user32.SetWindowLongW(hwnd, GWL_EXSTYLE, style)


def run_gui(dict_path: Optional[Path]) -> None:
    import tkinter as tk
    from tkinter import ttk

    enable_windows_dpi_awareness()
    cfg_path = Path(__file__).resolve().parent / "console_overlay_config.json"

    root = tk.Tk()
    root.title(f"GTA VI Konsol Türkçe Çeviri Overlay v{APP_VERSION}")
    root.configure(bg="#111624")
    root.resizable(False, False)
    root.attributes("-topmost", True)

    sw = root.winfo_screenwidth()
    sh = root.winfo_screenheight()

    # Load saved config or default to bottom subtitle band
    default_cfg = {
        "capture": [int(sw * 0.16), int(sh * 0.76), int(sw * 0.68), int(sh * 0.18)],
        "overlay_pos": [int(sw * 0.14), int(sh * 0.80)],
        "overlay_width": int(sw * 0.72),
        "font_size": 22,
        "interval_ms": 200,
        "fallback_online": False,
    }
    cfg = dict(default_cfg)
    if cfg_path.is_file():
        try:
            loaded_cfg = json.loads(cfg_path.read_text(encoding="utf-8"))
            if isinstance(loaded_cfg, dict):
                cfg.update(loaded_cfg)
        except Exception:
            pass

    def save_cfg() -> None:
        try:
            cfg_path.write_text(json.dumps(cfg, indent=2), encoding="utf-8")
        except Exception:
            pass

    # --- Subtitle Overlay Window ---
    overlay = tk.Toplevel(root)
    overlay.overrideredirect(True)
    overlay.attributes("-topmost", True)
    overlay.attributes("-alpha", 0.88)
    overlay.configure(bg="#0B0D14")
    ox, oy = cfg["overlay_pos"]
    ow = cfg["overlay_width"]
    overlay.geometry(f"{ow}x120+{ox}+{oy}")

    sub_var = tk.StringVar(
        value="GTA VI Konsol Türkçe Overlay hazır — Bölge seçip oyuna geçin."
    )
    sub_lbl = tk.Label(
        overlay,
        textvariable=sub_var,
        bg="#0B0D14",
        fg="#F8FAFC",
        font=("Segoe UI", cfg["font_size"], "bold"),
        wraplength=max(320, ow - 32),
        justify="center",
        padx=16,
        pady=12,
    )
    sub_lbl.pack(fill="both", expand=True)

    overlay.update_idletasks()
    overlay_hwnd = ctypes.windll.user32.GetParent(overlay.winfo_id()) if os.name == "nt" else 0
    if not overlay_hwnd:
        overlay_hwnd = overlay.winfo_id()
    overlay_locked = tk.BooleanVar(value=True)
    set_click_through(overlay_hwnd, True)

    drag_state = {"x": 0, "y": 0}

    def on_overlay_down(ev) -> None:
        if overlay_locked.get():
            return
        drag_state["x"] = ev.x_root - overlay.winfo_x()
        drag_state["y"] = ev.y_root - overlay.winfo_y()

    def on_overlay_drag(ev) -> None:
        if overlay_locked.get():
            return
        nx = ev.x_root - drag_state["x"]
        ny = ev.y_root - drag_state["y"]
        overlay.geometry(f"+{nx}+{ny}")
        cfg["overlay_pos"] = [nx, ny]

    def on_overlay_up(_ev) -> None:
        if not overlay_locked.get():
            save_cfg()

    sub_lbl.bind("<ButtonPress-1>", on_overlay_down)
    sub_lbl.bind("<B1-Motion>", on_overlay_drag)
    sub_lbl.bind("<ButtonRelease-1>", on_overlay_up)

    # --- Control Panel UI ---
    style = ttk.Style()
    try:
        style.theme_use("clam")
    except Exception:
        pass

    pad = {"padx": 10, "pady": 5}
    status_var = tk.StringVar(value="Sözlük ve Windows OCR yükleniyor...")
    region_var = tk.StringVar(
        value=f"Alan: {cfg['capture'][0]},{cfg['capture'][1]} ({cfg['capture'][2]}×{cfg['capture'][3]})"
    )
    last_ocr_var = tk.StringVar(value="OCR: —")
    paused_var = tk.BooleanVar(value=False)
    fallback_var = tk.BooleanVar(value=bool(cfg.get("fallback_online", False)))
    interval_var = tk.IntVar(value=int(cfg.get("interval_ms", 200)))

    hdr = tk.Label(
        root,
        text="GTA VI Türkçe Yama — Konsol Canlı Çeviri (PS5 / Xbox)",
        bg="#111624",
        fg="#22D3EE",
        font=("Segoe UI", 11, "bold"),
    )
    hdr.pack(**pad)

    tk.Label(
        root, textvariable=status_var, bg="#111624", fg="#A3B1CC", font=("Segoe UI", 9)
    ).pack(padx=10, pady=(0, 4))

    tk.Label(
        root, textvariable=region_var, bg="#111624", fg="#CBD5E1", font=("Consolas", 9)
    ).pack(padx=10, pady=(0, 4))

    btn_row1 = tk.Frame(root, bg="#111624")
    btn_row1.pack(fill="x", **pad)

    def open_region_selector() -> None:
        was_paused = paused_var.get()
        paused_var.set(True)
        sel = tk.Toplevel(root)
        sel.overrideredirect(True)
        sel.attributes("-topmost", True)
        sel.attributes("-alpha", 0.30)
        sel.geometry(f"{sw}x{sh}+0+0")
        sel.configure(bg="#000000")
        canvas = tk.Canvas(sel, bg="#000000", highlightthickness=0, cursor="crosshair")
        canvas.pack(fill="both", expand=True)
        canvas.create_text(
            sw // 2,
            48,
            text="Altyazı veya menü bölgesini fare ile sürükleyip seçin (ESC = İptal)",
            fill="#22D3EE",
            font=("Segoe UI", 16, "bold"),
        )
        box = {"x0": 0, "y0": 0, "rect": None}

        def on_down(e):
            box["x0"], box["y0"] = e.x_root, e.y_root
            if box["rect"]:
                canvas.delete(box["rect"])
            box["rect"] = canvas.create_rectangle(
                e.x, e.y, e.x, e.y, outline="#22D3EE", width=3
            )

        def on_move(e):
            if box["rect"]:
                canvas.coords(box["rect"], box["x0"], box["y0"], e.x_root, e.y_root)

        def on_up(e):
            x1, y1 = min(box["x0"], e.x_root), min(box["y0"], e.y_root)
            x2, y2 = max(box["x0"], e.x_root), max(box["y0"], e.y_root)
            if x2 - x1 >= 32 and y2 - y1 >= 18:
                cfg["capture"] = [x1, y1, x2 - x1, y2 - y1]
                region_var.set(f"Alan: {x1},{y1} ({x2 - x1}×{y2 - y1})")
                save_cfg()
                if worker_holder["w"]:
                    worker_holder["w"].reset_diff()
            sel.destroy()
            paused_var.set(was_paused)

        sel.bind("<Escape>", lambda _e: (sel.destroy(), paused_var.set(was_paused)))
        canvas.bind("<ButtonPress-1>", on_down)
        canvas.bind("<B1-Motion>", on_move)
        canvas.bind("<ButtonRelease-1>", on_up)
        sel.focus_force()

    def toggle_lock() -> None:
        new_locked = not overlay_locked.get()
        overlay_locked.set(new_locked)
        set_click_through(overlay_hwnd, new_locked)
        if new_locked:
            lock_btn.config(text="Altyazıyı Taşı (Kilidi Aç)")
            overlay.configure(highlightthickness=0)
        else:
            lock_btn.config(text="Konumu Kilitle (Tıklama Geçirgen)")
            overlay.configure(highlightthickness=2, highlightbackground="#22D3EE")

    def toggle_pause() -> None:
        paused_var.set(not paused_var.get())
        pause_btn.config(text="Devam Et" if paused_var.get() else "Duraklat")

    def adjust_font(delta: int) -> None:
        cfg["font_size"] = max(12, min(42, cfg["font_size"] + delta))
        sub_lbl.config(font=("Segoe UI", cfg["font_size"], "bold"))
        save_cfg()

    tk.Button(
        btn_row1,
        text="Bölge Seç (Altyazı Alanı)",
        command=open_region_selector,
        bg="#FF3E9D",
        fg="white",
        activebackground="#E11D74",
        relief="flat",
        padx=10,
        pady=6,
        font=("Segoe UI", 9, "bold"),
    ).pack(side="left", expand=True, fill="x", padx=(0, 6))

    lock_btn = tk.Button(
        btn_row1,
        text="Altyazıyı Taşı (Kilidi Aç)",
        command=toggle_lock,
        bg="#191F30",
        fg="#EEF2FF",
        relief="flat",
        padx=10,
        pady=6,
        font=("Segoe UI", 9),
    )
    lock_btn.pack(side="left", expand=True, fill="x")

    btn_row2 = tk.Frame(root, bg="#111624")
    btn_row2.pack(fill="x", **pad)

    pause_btn = tk.Button(
        btn_row2,
        text="Duraklat",
        command=toggle_pause,
        bg="#191F30",
        fg="#EEF2FF",
        relief="flat",
        padx=10,
        pady=5,
        font=("Segoe UI", 9),
    )
    pause_btn.pack(side="left", padx=(0, 6))

    tk.Button(
        btn_row2,
        text="A-",
        command=lambda: adjust_font(-2),
        bg="#191F30",
        fg="#EEF2FF",
        relief="flat",
        width=4,
    ).pack(side="left", padx=(0, 4))
    tk.Button(
        btn_row2,
        text="A+",
        command=lambda: adjust_font(2),
        bg="#191F30",
        fg="#EEF2FF",
        relief="flat",
        width=4,
    ).pack(side="left", padx=(0, 8))

    def on_fallback_toggle() -> None:
        cfg["fallback_online"] = bool(fallback_var.get())
        save_cfg()

    tk.Checkbutton(
        btn_row2,
        text="Çevrimiçi Yedek (OCR hatası için)",
        variable=fallback_var,
        command=on_fallback_toggle,
        bg="#111624",
        fg="#CBD5E1",
        selectcolor="#191F30",
        activebackground="#111624",
        activeforeground="#FFFFFF",
        font=("Segoe UI", 9),
    ).pack(side="left")

    tk.Label(
        root,
        textvariable=last_ocr_var,
        bg="#0B0D14",
        fg="#94A3B8",
        font=("Consolas", 8),
        anchor="w",
        padx=8,
        pady=5,
        width=62,
    ).pack(fill="x", padx=10, pady=(4, 10))

    # --- Background loader & OCR loop ---
    stop_evt = threading.Event()
    ui_queue: queue.Queue[tuple[str, str, str]] = queue.Queue()
    worker_holder: dict[str, Optional[WindowsOcrWorker]] = {"w": None}
    dictionary = TrbinDictionary()
    fallback_cache = OnlineFallbackCache()

    def bg_loop() -> None:
        t0 = time.perf_counter()
        count = dictionary.load_auto(dict_path)
        dt_ms = (time.perf_counter() - t0) * 1000
        if count == 0:
            ui_queue.put(
                (
                    "status",
                    "HATA: gta6_tr.trbin veya gta6_tr.dll bulunamadı! Yanına koyun.",
                    "",
                )
            )
            return
        try:
            w = WindowsOcrWorker("en-US")
            worker_holder["w"] = w
        except Exception as exc:
            ui_queue.put(("status", f"OCR Hatası: {exc}", ""))
            return

        ui_queue.put(
            (
                "status",
                f"Hazır · {count:,} satır ({dictionary.source_name}, {dt_ms:.0f} ms) · OCR: {w.lang}",
                "",
            )
        )

        last_joined = ""
        last_seen_ts = time.monotonic()

        while not stop_evt.is_set():
            if paused_var.get():
                time.sleep(0.1)
                continue

            x, y, rw, rh = cfg["capture"]
            try:
                res = w.ocr_region(x, y, rw, rh, upscale=2, force=False)
            except Exception as exc:
                ui_queue.put(("status", f"OCR uyarısı: {exc}", ""))
                time.sleep(0.5)
                continue

            if res.get("ok") and res.get("changed"):
                lines = res.get("lines") or []
                if isinstance(lines, str):
                    lines = [lines]
                joined = " ".join(clean_ocr_text(s) for s in lines if clean_ocr_text(s))

                if not joined:
                    # Clear subtitle after brief silence
                    if last_joined and (time.monotonic() - last_seen_ts) > 1.2:
                        last_joined = ""
                        ui_queue.put(("sub", "", "OCR: (boş)"))
                elif joined != last_joined:
                    last_joined = joined
                    last_seen_ts = time.monotonic()
                    tr, tag = dictionary.translate_ocr_lines(lines)
                    if tr:
                        ui_queue.put(("sub", tr, f"[Sözlük 0ms] {joined[:70]}"))
                    elif fallback_var.get():
                        tr_fb = fallback_cache.translate(joined)
                        if tr_fb:
                            ui_queue.put(("sub", tr_fb, f"[Çevrimiçi Yedek] {joined[:64]}"))
                        else:
                            ui_queue.put(("ocr_only", "", f"[Eşleşmedi] {joined[:70]}"))
                    else:
                        ui_queue.put(("ocr_only", "", f"[Eşleşmedi] {joined[:70]}"))
            elif last_joined and (time.monotonic() - last_seen_ts) > 6.0:
                last_joined = ""
                ui_queue.put(("sub", "", "OCR: (bekleniyor)"))

            time.sleep(max(0.08, interval_var.get() / 1000.0))

    def pump_ui() -> None:
        try:
            while True:
                kind, a, b = ui_queue.get_nowait()
                if kind == "status":
                    status_var.set(a)
                elif kind == "sub":
                    sub_var.set(a)
                    if a:
                        overlay.deiconify()
                        # Auto-fit height to content
                        overlay.update_idletasks()
                        req_h = max(64, min(320, sub_lbl.winfo_reqheight() + 8))
                        overlay.geometry(
                            f"{cfg['overlay_width']}x{req_h}+{overlay.winfo_x()}+{overlay.winfo_y()}"
                        )
                    else:
                        overlay.withdraw()
                    if b:
                        last_ocr_var.set(b)
                elif kind == "ocr_only":
                    last_ocr_var.set(b)
        except queue.Empty:
            pass
        if not stop_evt.is_set():
            root.after(40, pump_ui)

    def on_close() -> None:
        stop_evt.set()
        save_cfg()
        if worker_holder["w"]:
            worker_holder["w"].close()
        root.destroy()

    root.protocol("WM_DELETE_WINDOW", on_close)
    threading.Thread(target=bg_loop, daemon=True).start()
    root.after(40, pump_ui)
    root.mainloop()


def run_cli_test(image_path: Path, dict_path: Optional[Path]) -> int:
    t0 = time.perf_counter()
    dictionary = TrbinDictionary()
    count = dictionary.load_auto(dict_path)
    load_ms = (time.perf_counter() - t0) * 1000
    print(f"[DICT] Loaded {count:,} hashes from {dictionary.source_name} in {load_ms:.0f} ms")
    if count == 0:
        print("[ERROR] gta6_tr.trbin / gta6_tr.dll not found!")
        return 1

    worker = WindowsOcrWorker("en-US")
    try:
        t1 = time.perf_counter()
        res = worker.ocr_file(str(image_path.resolve()), upscale=2)
        ocr_ms = (time.perf_counter() - t1) * 1000
        print(f"[OCR]  Engine={worker.lang} | {ocr_ms:.0f} ms | ok={res.get('ok')}")
        if not res.get("ok"):
            print("[ERROR]", res.get("error"))
            return 2
        lines = res.get("lines") or []
        if isinstance(lines, str):
            lines = [lines]
        print(f"[OCR]  Lines ({len(lines)}): {lines!r}")
        tr, tag = dictionary.translate_ocr_lines(lines)
        print(f"[TR]   Tag={tag} -> {tr!r}")
        return 0 if tr else 3
    finally:
        worker.close()


def main() -> int:
    ap = argparse.ArgumentParser(
        description="GTA VI Türkçe Yama — Konsol Ekran Yakalama Canlı Çeviri Overlay"
    )
    ap.add_argument("--dict", type=Path, default=None, help="gta6_tr.trbin veya gta6_tr.dll yolu")
    ap.add_argument(
        "--test-image",
        type=Path,
        default=None,
        help="Belirtilen görüntü üzerinde OCR + .trbin eşleştirme testi çalıştırır",
    )
    args = ap.parse_args()

    if args.test_image:
        return run_cli_test(args.test_image, args.dict)
    run_gui(args.dict)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
