#!/usr/bin/env python3
"""
GTA VI Türkçe Yama Release Packager (.trbin builder)
----------------------------------------------------
Converts translated JSON/TSV files (or Colab's turkish_mod_pack.zip) into a
copyright-clean, ultra-fast hash-indexed binary pack (`gta6_tr.trbin`) containing
ONLY 64-bit FNV-1a hashes and Turkish translations (zero English source text!).

Usage:
  python tools/pack_release.py --inputs path/to/turkish_mod_pack.zip ../turkish_menu_test/settings_full_tr.json ../turkish_menu_test/pause_menu_tr.json
  python tools/pack_release.py --auto   # Auto-discovers local menu JSONs + any TSV/ZIP in ../turkish_project/build/
"""

import argparse
import json
import re
import shutil
import struct
import zipfile
from pathlib import Path

FNV1A_OFFSET = 0xCBF29CE484222325
FNV1A_PRIME = 0x00000100000001B3
MASK64 = 0xFFFFFFFFFFFFFFFF
RAGE_TAG_RX = re.compile(r"~[^~]+~")

README_MD = """# GTA VI Türkçe Yama (v3.1) — Kurulum Rehberi

## 1. PortWatch / AmericasLauncher ile Otomatik Kurulum (En Kolay)
PortWatch üzerinden tek tıkla kurduğunuzda `gta6_tr.dll` otomatik olarak seçtiğiniz başlatıcının `mods` klasörüne yerleştirilir.

## 2. Manuel Kurulum (VODKA, LARP, VIctory, ViceHook)
1. Oyunu kapatın.
2. Başlatıcınızın `mods` klasörünü açın:
   - **VODKA / LARP (LarpCity):** `%LOCALAPPDATA%\\larp\\mods` *(veya VODKA → Mods → Open folder)*
   - **VIctory:** `%LOCALAPPDATA%\\victory\\mods`
   - **ViceHook / ASI yükleyici:** Gerekirse `gta6_tr.dll` dosyasının adını `gta6_tr.asi` yapın.
3. Bu ZIP içindeki **TEK dosyayı** doğrudan `mods` klasörüne atın:
   - `gta6_tr.dll` *(575.000+ oyun girdisi / 450.175+ benzersiz satır Türkçe çeviri dosyanın içine gömülüdür, ek dosya gerekmez)*
4. Başlatıcıda Mods listesini yenileyip `gta6_tr.dll` modunu etkinleştirin ve oyunu başlatın.

## 3. Sorun Giderme & Özelleştirme
- Mod çalıştığında aynı klasörde `gta6_tr.log` oluşturur.
- Orijinal oyun dosyalarınız (`.rpf` / `.exe`) **hiç değiştirilmez**.
- Kendi özel çeviri düzeltmelerinizi eklemek için aynı klasöre `custom_tr.json` bırakabilirsiniz.
"""


def fnv1a_64(data: bytes) -> int:
    h = FNV1A_OFFSET
    for b in data:
        h ^= b
        h = (h * FNV1A_PRIME) & MASK64
    return h


def unescape_tsv(s: str) -> str:
    if "\\" not in s:
        return s
    out = []
    i, n = 0, len(s)
    while i < n:
        if s[i] == "\\" and i + 1 < n:
            nxt = s[i + 1]
            out.append({"t": "\t", "n": "\n", "r": "\r", "\\": "\\"}.get(nxt, "\\" + nxt))
            i += 2
        else:
            out.append(s[i])
            i += 1
    return "".join(out)


def classify_priority(name: str) -> int:
    low = name.lower()
    if low.startswith("qa_fixes"):
        return 8
    if low.startswith("custom"):
        return 7
    if low.startswith("pause_menu"):
        return 6
    if low.startswith("settings"):
        return 5
    if low == "menu_tr_test.json":
        return 4
    if low.startswith("stage3"):
        return 1
    if low.startswith("stage2"):
        return 2
    return 3


def tr_upper(text: str) -> str:
    """Turkish-aware uppercase that preserves RAGE ~...~ tags."""
    out = []
    pos = 0
    for m in RAGE_TAG_RX.finditer(text):
        seg = text[pos : m.start()]
        out.append(seg.replace("i", "İ").replace("ı", "I").upper())
        out.append(m.group(0))
        pos = m.end()
    seg = text[pos:]
    out.append(seg.replace("i", "İ").replace("ı", "I").upper())
    return "".join(out)


def fix_turkish_caps(en: str, tr: str) -> str:
    """Fix Turkish uppercase 'I' issues in ALL-CAPS English strings or mixed ALL-CAPS Turkish words."""
    en_no_tags = RAGE_TAG_RX.sub("", en)
    en_letters = [c for c in en_no_tags if c.isalpha()]
    if len(en_letters) >= 3 and len(en) <= 35 and all(c.isupper() for c in en_letters):
        return tr_upper(tr)
    # Fix any stray lowercase 'ı' embedded inside an already ALL-CAPS Turkish word (e.g. KALDıR -> KALDIR)
    if "ı" in tr:
        def fix_word(m):
            w = m.group(0)
            if sum(1 for c in w if c.isupper()) >= 2:
                return w.replace("ı", "I")
            return w
        tr = re.sub(r"[A-Za-zÇĞİÖŞÜçğıöşü]+", fix_word, tr)
    return tr


def load_pairs_from_bytes(name: str, raw: bytes):
    low = name.lower()
    pairs = []
    if low.endswith(".tsv"):
        for line in raw.decode("utf-8-sig").splitlines():
            if not line.strip() or line.startswith("#") or "\t" not in line:
                continue
            en, tr = line.split("\t", 1)
            en_u = unescape_tsv(en)
            tr_u = unescape_tsv(tr)
            if en_u and tr_u and en_u != tr_u:
                pairs.append((en_u, tr_u))
    elif low.endswith(".json"):
        obj = json.loads(raw.decode("utf-8-sig"))
        tr_dict = obj.get("translations", obj)
        for k, v in tr_dict.items():
            if isinstance(k, str) and isinstance(v, str) and not k.startswith("_") and k and v:
                pairs.append((k, v))
    return pairs


def collect_sources(paths):
    sources = []  # (priority, name, [(en, tr), ...])
    seen = set()
    for p_str in paths:
        p = Path(p_str)
        if not p.exists():
            print(f"[SKIP] Bulunamadi: {p}")
            continue
        if p.suffix.lower() == ".zip":
            with zipfile.ZipFile(p, "r") as zf:
                for info in zf.infolist():
                    if info.is_dir():
                        continue
                    fname = Path(info.filename).name
                    if fname.lower().endswith((".tsv", ".json")):
                        pairs = load_pairs_from_bytes(fname, zf.read(info.filename))
                        sources.append((classify_priority(fname), fname, pairs))
        elif p.is_dir():
            for child in sorted(p.iterdir()):
                if child.is_file() and child.suffix.lower() in (".tsv", ".json"):
                    rp = child.resolve()
                    if rp in seen:
                        continue
                    seen.add(rp)
                    pairs = load_pairs_from_bytes(child.name, child.read_bytes())
                    sources.append((classify_priority(child.name), child.name, pairs))
        else:
            rp = p.resolve()
            if rp in seen:
                continue
            seen.add(rp)
            pairs = load_pairs_from_bytes(p.name, p.read_bytes())
            sources.append((classify_priority(p.name), p.name, pairs))

    sources.sort(key=lambda x: (x[0], x[1].lower()))
    return sources


def main():
    repo_dir = Path(__file__).resolve().parent.parent
    game_dir = repo_dir.parent

    ap = argparse.ArgumentParser(description="Build copyright-clean gta6_tr.trbin release pack")
    ap.add_argument("--inputs", nargs="*", default=[], help="Input .tsv, .json, .zip files or folders")
    ap.add_argument("--auto", action="store_true", help="Auto-discover local menu JSONs and build/ outputs")
    ap.add_argument("--out-dir", default=str(repo_dir / "release"), help="Output release folder")
    args = ap.parse_args()

    inputs = list(args.inputs)
    if args.auto or not inputs:
        candidates = [
            game_dir / "turkish_project" / "build",
            game_dir / "turkish_menu_test" / "missing_story_tr.json",
            game_dir / "turkish_menu_test" / "settings_full_tr.json",
            game_dir / "turkish_menu_test" / "pause_menu_tr.json",
            game_dir / "turkish_menu_test" / "menu_tr_test.json",
            game_dir / "turkish_menu_test" / "qa_fixes_tr.json",
        ]
        inputs.extend(str(c) for c in candidates if c.exists())

    sources = collect_sources(inputs)
    if not sources:
        raise SystemExit("HATA: Girdi ceviri dosyasi bulunamadi! --inputs ile .tsv/.json/.zip verin.")

    # Merge in strict priority order, validating RAGE tags and checking 64-bit hash collisions
    hash_to_tr = {}
    hash_to_en = {}
    skipped_bad_tags = 0
    collisions = 0

    for prio, name, pairs in sources:
        added = 0
        removed = 0
        for en, tr in pairs:
            if sorted(RAGE_TAG_RX.findall(en)) != sorted(RAGE_TAG_RX.findall(tr)):
                skipped_bad_tags += 1
                continue
            tr = fix_turkish_caps(en, tr)
            h = fnv1a_64(en.encode("utf-8"))
            if h in hash_to_en and hash_to_en[h] != en:
                collisions += 1
                continue
            if en == tr:
                # High-priority identity override (e.g. WhatUp -> WhatUp, ~COLOR_WHITE~Min~s~ -> ~COLOR_WHITE~Min~s~):
                # remove any lower-priority mistranslation so the game keeps the original English string cleanly!
                if h in hash_to_tr:
                    del hash_to_tr[h]
                    del hash_to_en[h]
                    removed += 1
                continue
            hash_to_en[h] = en
            hash_to_tr[h] = tr.encode("utf-8")
            added += 1
        note = f" ({removed} reverted to original)" if removed else ""
        print(f"  [prio={prio}] {name:30s} -> {added:7,} entries{note}")

    print(f"\nMerged unique hashes: {len(hash_to_tr):,} | skipped tag mismatches: {skipped_bad_tags} | hash collisions: {collisions}")

    out_dir = Path(args.out_dir)
    out_dir.mkdir(parents=True, exist_ok=True)
    trbin_path = out_dir / "gta6_tr.trbin"

    # Write TRB1 binary format:
    # Header (16B): b"TRB1" | u32 version=1 | u32 count | u32 flags=0
    # Records:      u64 fnv1a_64 | u32 utf8_len | utf8_bytes
    with open(trbin_path, "wb") as f:
        f.write(struct.pack("<4sIII", b"TRB1", 1, len(hash_to_tr), 0))
        for h in sorted(hash_to_tr.keys()):
            tb = hash_to_tr[h]
            f.write(struct.pack("<QI", h, len(tb)))
            f.write(tb)

    print(f"Wrote {trbin_path} ({trbin_path.stat().st_size / (1024 * 1024):.2f} MB — ZERO English source text!)")

    # Package ready-to-upload GitHub Release ZIP if compiled DLL exists
    dll_candidates = [
        repo_dir / "target" / "release" / "gta6_tr.dll",
        out_dir / "gta6_tr.dll",
    ]
    dll_path = next((p for p in dll_candidates if p.exists()), None)
    if dll_path:
        if dll_path != out_dir / "gta6_tr.dll":
            shutil.copy2(dll_path, out_dir / "gta6_tr.dll")
        dll_size = (out_dir / "gta6_tr.dll").stat().st_size
        is_standalone = dll_size > 1_000_000
        zip_path = out_dir / "GTA6-Turkce-Yama.zip"
        with zipfile.ZipFile(zip_path, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as zf:
            zf.write(out_dir / "gta6_tr.dll", "gta6_tr.dll")
            if not is_standalone:
                zf.write(trbin_path, "gta6_tr.trbin")
            zf.writestr("README.md", README_MD)
        mode_note = "standalone single-DLL (PortWatch auto-install ready!)" if is_standalone else "split DLL + .trbin"
        print(f"Packaged GitHub Release ZIP -> {zip_path} ({zip_path.stat().st_size / (1024 * 1024):.2f} MB, {mode_note})")
    else:
        print("[INFO] gta6_tr.dll henuz derlenmemis; 'cargo build --release --features embedded-pack' sonrasi tekrar calistirin.")


if __name__ == "__main__":
    main()
