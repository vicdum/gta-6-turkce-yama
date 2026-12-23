![GTA VI Türkçe Yama](assets/banner.png)

# GTA 6 Türkçe Yama — Windows + PengVIn (Linux) + Konsol (PS5/Xbox) %100 Türkçe Altyazı ve Menü

[![Sürüm](https://img.shields.io/github/v/release/vicdum/gta-6-turkce-yama?label=Sürüm&color=2ea44f&style=flat-square)](../../releases/latest)
[![Toplam İndirme](https://img.shields.io/github/downloads/vicdum/gta-6-turkce-yama/total?label=%C4%B0ndirme&color=16a34a&style=flat-square)](../../releases/latest)
[![Yükleyici](https://img.shields.io/badge/Yükleyici-v4.0.0%20Hibrit%200ms%20CText::Get%20Hook-d97706?style=flat-square)](../../releases/latest)
[![PengVIn](https://img.shields.io/badge/PengVIn%20Linux-İlk%20ve%20Tek%20Yerel%20ABI%20v1%20Modu-0ea5e9?style=flat-square)](#pengvin-linux--yerel-so-mod-paketi)
[![Kapsam](https://img.shields.io/badge/Kapsam-575.000%2B%20Oyun%20Girdisi%20(450.175%20Benzersiz%20Satır)-2563eb?style=flat-square)](#çeviri-kapsamı)
[![Konsol](https://img.shields.io/badge/PS5%20%7C%20Xbox-Canlı%20OCR%20Altyazı%20Overlay-e11d48?style=flat-square)](#ps5--xbox-series-xs--ekran-yakalama-canlı-çeviri-overlay)
[![Uyumluluk](https://img.shields.io/badge/Başlatıcı-PengVIn%20|%20PortWatch%20|%20VODKA%20|%20victory--bogdy%20|%20LARP%20|%20ReVive-6d28d9?style=flat-square)](#gta-6-türkçe-yama-nasıl-kurulur)
[![Web Sayfası](https://img.shields.io/badge/Web-GitHub%20Pages-db2777?style=flat-square)](https://vicdum.github.io/gta-6-turkce-yama/)
[![Sponsor Clou.TR](assets/sponsor-cloutr.png)](https://clou.tr)
[![Lisans](https://img.shields.io/badge/Lisans-MIT-64748b?style=flat-square)](LICENSE)

Grand Theft Auto VI (GTA 6 / GTA VI) için açık kaynaklı, ücretsiz ve sansürsüz **%100 Türkçe yama** (**575.000+ oyun girdisi / 450.175 benzersiz satır**) — aynı zamanda **Linux üzerindeki PengVIn portu için yerel ABI v1 (`libgta6_tr.so`) desteği sunan ilk ve tek Türkçe yama**. `v4.0.0` ile eklenen **hibrit 0 ms `CText::Get` kancası + `PRD0` güvenlik ağı** sayesinde tüm menüler, ayarlar, hikaye görevleri ve açık dünya altyazıları **İngilizce görünmeden 0 ms gecikmeyle** anında Türkçeleştirilir. Konsol oyuncuları (**PS5 / Xbox Series X|S**) için de sıfır bağımlılıklı, çevrimdışı **ekran yakalama canlı altyazı overlay'i** ([`console_overlay/`](console_overlay/)) dahildir.

> **Linux / PengVIn Kullanıcıları:** PengVIn'de Wine veya ek çeviri katmanı olmadan doğrudan yerel `.so` olarak çalışan ilk ve tek GTA VI Türkçe yamasıdır. `host->hooks.stage_entry` üzerinden 0 ms `CText::Get` kancası + VRAM tutarlı `PRD0` güvenlik ağı ile `glibc 2.34+` uyumludur (SteamOS / Steam Deck, Arch, CachyOS, Bazzite, Fedora, Ubuntu 22.04+) ve oyun içinde **Duraklat → Ayarlar → PengVIn → Mods** menüsünden canlı açılıp kapatılabilir.

**Web sayfası ve kurulum rehberi:** [vicdum.github.io/gta-6-turkce-yama](https://vicdum.github.io/gta-6-turkce-yama/)  
**İndirme:** Windows için PortWatch / AmericasLauncher üzerinden tek tıkla kurabilir ya da [Releases](../../releases/latest) sayfasından `GTA6-Turkce-Yama.zip` (~13 MB) paketini indirebilirsiniz. Aynı sürümde **Linux / PengVIn** için `GTA6-Turkce-Yama-PengVIn-Linux.zip` (~13,6 MB) ve **PS5 / Xbox Series X|S** için `GTA6-Turkce-Yama-Konsol-Overlay.zip` (~12,8 MB) hazır olarak yer alır.

---

## Oyun İçi Ekran Görüntüleri

| Harita ve Görev Ekranı | Silah Çarkı | Telefon Haberleri |
| :---: | :---: | :---: |
| ![GTA 6 Türkçe Yama harita ve BuckMe görev ekranı](assets/screenshots/3-harita-buckme.jpg) | ![GTA 6 Türkçe Yama silah çarkı](assets/screenshots/2-silah-carki.jpg) | ![GTA 6 Türkçe Yama telefon haber akışı](assets/screenshots/1-telefon-haberler.jpg) |

---

## Çeviri Kapsamı

Yamada oyunun tüm dil paketlerindeki (`data.rpf`, `story000.rpf`, `shared_minigame000.rpf`) metinler yer alır. Çevirilerde GTA serisinin sokak dili, karakter üslubu ve argosu sansürlenmeden korunmuştur; oyun içi testlerde yakalanan terim hataları (`Kara Gün Fonu`, `Dörtlüler`, `Dipçikler`, `Şarjörler`, `Sakinleştir`, `Vücut Şekli` rehberleri vb.) düzenli olarak düzeltilir.

| Bölüm | İçerik | Benzersiz Satır | Durum |
| :--- | :--- | ---: | :--- |
| Menü ve Ayarlar | Ana menü, duraklatma menüsü, tüm ayar başlıkları ve açıklamaları, kayıt/yükleme ekranları | 817 | Tamamlandı |
| Arayüz ve Sistem | HUD, görev hedefleri, eğitim ipuçları, telefon uygulamaları, silah/araç/eşya açıklamaları | 23.436 | Tamamlandı |
| Ana Hikaye | Jason ve Lucia görev diyalogları, telefon konuşmaları, ara sahne altyazıları | 200.089 | Tamamlandı |
| Açık Dünya | NPC konuşmaları, VCPD polis telsizi, WAiNK paylaşımları, dükkanlar ve mini oyunlar | 224.619 | Tamamlandı |
| QA Düzeltmeleri ve Eksik Görev/Diyaloglar | Oyun içi test düzeltmeleri, 1. Faz kısa UI denetimi (+309 yeni kural: `Kilidi Aç`, `Bilardo`, `Kasa`, `Bagajı Boşalt`, `Zorla Aç`, `Rehinci Dükkanı` vb.), kaymış satır onarımları, BuckMe ve Vücut Şekli rehberleri | 1.990+ | v1.2.0 |
| **Toplam** | **575.000+ Oyun Girdisi (Tüm dil arşivleri — 0 hash çakışması)** | **450.175** | **%100** |

---

## Teknik Yapı ve Diğer Yamalardan Farkı

Piyasadaki çoğu GTA 6 Türkçe yaması ya kapalı kaynaklı `.exe` kurucularla gelir ya da `.rpf` dosya değişimi gerektirir. Bu projede hem hız hem uyumluluk için **hibrit `v4.0.0` mimarisi** kullanıldı:

- **Hibrit 0 ms `CText::Get` kancası + `PRD0` güvenlik ağı (`v4.0.0`):** Oyun metin arama fonksiyonu (`CText::Get`, imza taramalı + mevcut `E9` kancalarına zincirlenebilir) hem Windows'ta hem Linux PengVIn'de (`host->hooks.stage_entry` / `install_detour`) anlık olarak yakalanır. Yeni açılan menüler, ara sahneler ve görev altyazıları **İngilizce görünmeden 0 ms'de** Türkçe döner; bellek yapısı değişse bile arka plandaki düşük öncelikli `PRD0` tarayıcı otomatik güvenlik ağı olarak devrededir.
- **Windows'ta tek dosya (`gta6_tr.dll`), Linux'ta yerel PengVIn modu (`libgta6_tr.so`), Konsolda canlı OCR overlay:** Windows sürümünde **575.000+ oyun girdisi (450.175 benzersiz satır)** 64-bit FNV-1a hash indeksli paket olarak doğrudan DLL içine gömülüdür. Linux'ta PengVIn'in yerel ABI v1'ine uyumlu `libgta6_tr.so`, PS5 / Xbox Series X|S içinse sıfır bağımlılıklı canlı ekran yakalama overlay'i (`console_overlay/`) sunulur.
- **Sıfır dosya müdahalesi:** Orijinal `.rpf` ve `.exe` dosyalarına dokunulmaz. Başlatıcıdan modu kapattığınızda (PengVIn'de oyun içi **Ayarlar → PengVIn → Mods** üzerinden bile — `CText::Get` kancası dahil anlık kapanır) veya dosyayı kaldırdığınızda oyun hemen İngilizce haline döner.
- **Tüm Windows ve Linux başlatıcılarıyla uyumlu:** **PengVIn (Linux — yerel `.so`)**, VODKA (`v0.8.x` / `v0.9.0`), PortWatch / AmericasLauncher, LARP / LarpCity, vodka-rdna, victory-bogdy, larp-more-better (LMB), DarlingLucia, clancy-larp, ReVive, VIctory ve ViceHook (`.asi`) altında doğrudan çalışır.
- **Ek kütüphane istemez:** Saf Rust ile (harici crate olmadan) derlenir. Windows'ta statik CRT (`+crt-static`) kullanır (`VCRUNTIME140.dll` istemez), Linux'ta `ubuntu-22.04` üzerinde derlenerek `glibc 2.34` uyumluluğu sunar (SteamOS, Arch, CachyOS, Bazzite, Fedora, Ubuntu 22.04+).
- **Hızlı açılış ve sıfır CPU yükü:** Sözlük açılışta ~52 ms içinde tek bir bitişik bellek bloğuna yüklenir; kanca devredeyken arka plan güvenlik ağı 250 ms gevşek döngüye iner, sıfır first-chance bellek uyarısı (0 AV) üretir ve FPS üzerinde ölçülebilir bir etkisi yoktur.
- **Türkçe karakterler:** GTA VI'nın kendi fontları `ç, ğ, ı, İ, ö, ş, ü` harflerinin tamamını yerel olarak destekler; bozuk harf veya kutucuk çıkmaz.

---

## GTA 6 Türkçe Yama Nasıl Kurulur?

### PortWatch / AmericasLauncher (Tek Tık Otomatik Kurulum)

PortWatch kataloğundan **GTAVI Turkce Yama** sayfasını açıp **Install / Yükle** butonuna tıklamanız yeterlidir. Paket otomatik olarak seçili başlatıcının `mods` klasörüne kurulur.

> Daha önce eski bir sürümü elle kopyaladıysanız AmericasLauncher mevcut dosyanın üzerine yazmaz; güncellemeden önce `mods` klasöründeki eski `gta6_tr.dll` (ve varsa `gta6_tr.trbin`) dosyasını silip tekrar kurun.

### PengVIn (Linux — Yerel `.so` Mod Paketi)

1. [Releases](../../releases/latest) sayfasından **`GTA6-Turkce-Yama-PengVIn-Linux.zip`** (~13,6 MB) paketini indirin.
2. Arşivin içindeki **`gta6-turkce-yama/`** klasörünü (`mod.toml`, `libgta6_tr.so`, `gta6_tr.trbin`, `icon.png`, `README.md`, `images/`) PengVIn mod klasörüne çıkarın (`~/.config/PengVIn/config.toml` içindeki `[title] mods` dizini):
   ```bash
   unzip -o GTA6-Turkce-Yama-PengVIn-Linux.zip -d /pengvin/mods/yolunuz
   ```
3. PengVIn Launcher → **Mods** sekmesinde **GTA VI Türkçe Yama** modunun aktif olduğunu doğrulayıp oyunu başlatın.
4. Oyun açıkken **Duraklat → Ayarlar → PengVIn → Mods** menüsünden **Türkçe Yama Aktif** seçeneğini anlık olarak açıp kapatabilirsiniz.

> `libgta6_tr.so`, PengVIn ABI v1 (`pengvin_mod_entry`) ile yerel olarak çalışır; açılışta `host->hooks.stage_entry` (ve gerekirse `install_detour`) ile `CText::Get` fonksiyonunu 0 ms anlık Türkçeleştirmek üzere kancalar, ayrıca doğrudan `PRD0` okuyan bloklar için Vulkan birleşik bellek (`/dev/dri/renderD*`, `/dev/nvidia*`), `/memfd:` ve `/dmabuf:` bölgelerinde korumalı okuma (`host->memory_ext.run_guarded`) + VRAM tutarlı yazma (`host->memory.write`) güvenlik ağını korur. Mod günlüğü `mods/.pengvin/logs/gta6-turkce-yama.log` konumunda oluşur.

### VODKA (`v0.9.0+` / `v0.8.x`)

1. Oyunu kapatın ve [Releases](../../releases/latest) sayfasından `GTA6-Turkce-Yama.zip` dosyasını indirin.
2. VODKA'da **Mods -> Open folder** yolunu izleyin (`v0.9.0+`: `%LOCALAPPDATA%\vodka\mods`, eski sürümler: `%LOCALAPPDATA%\larp\mods`).
3. ZIP içindeki **`gta6_tr.dll`** dosyasını bu klasöre atın.
4. VODKA'ya dönüp **Refresh** yapın, `gta6_tr.dll` modunu aktif edin ve oyunu başlatın.

> **VODKA / AmericasLauncher Notu:** `v0.9.0` sürümünde VODKA varsayılan veri/mod dizinini `%LOCALAPPDATA%\vodka\mods` konumuna taşıdı. Eğer oyun İngilizce açılırsa `gta6_tr.dll` dosyasının hem `%LOCALAPPDATA%\vodka\mods` hem de (kullanıyorsanız) `vodka.exe` yanındaki `mods` klasöründe olduğundan emin olun.

### PS5 / Xbox Series X|S — Ekran Yakalama Canlı Çeviri Overlay

Konsol dosyalarına hiç dokunmadan **PS5 (PS Remote Play / Chiaki / HDMI Capture Card)** veya **Xbox Series X|S (Xbox Remote Play / OBS / Capture Card)** üzerinde canlı Türkçe altyazı ve menü çevirisi alabilirsiniz:

1. [Releases](../../releases/latest) sayfasından **`GTA6-Turkce-Yama-Konsol-Overlay.zip`** (~12,8 MB) paketini indirip bir klasöre çıkarın (Windows 10/11 + Python 3 yeterlidir; **`pip install` veya API anahtarı gerekmez**).
2. **`Baslat.bat`** dosyasına çift tıklayın.
3. **Bölge Seç (Altyazı Alanı)** ile PS Remote Play / Xbox / OBS penceresindeki altyazı alanını çizin.
4. Windows yerleşik çevrimdışı OCR (`Windows.Media.Ocr`) değişen her altyazıyı okuyup **450.175 benzersiz satırlık `gta6_tr.trbin`** sözlüğünde 0 ms'de eşleştirir ve tıklama geçirgen (click-through) yarı saydam Türkçe altyazı katmanı olarak yansıtır. Ayrıntılar için [`console_overlay/README.md`](console_overlay/README.md) dosyasına bakın.

### LARP / LarpCity / vodka-rdna / larp-more-better / DarlingLucia

1. `Win + R` ile `%LOCALAPPDATA%\larp\mods` klasörünü açın (yoksa oluşturun) ya da portun `.exe` dosyasının yanındaki `mods` klasörünü kullanın.
2. **`gta6_tr.dll`** dosyasını bu klasöre kopyalayın.
3. Özel mod klasörü kullanıyorsanız `LARP_MODS_DIR` değişkenini o klasöre yönlendirin (`LARP_NO_MODS=1` olmamalıdır).

### victory-bogdy / clancy-larp / ReVive / VIctory

Bu portlar kendi `mods` dizinlerini tarar — `gta6_tr.dll` dosyasını ilgili klasöre bırakmanız yeterlidir:
- **victory-bogdy:** `bogdy.exe` yanındaki `mods\` klasörü (veya `BOGDY_MODS_DIR`)
- **clancy-larp:** `%LOCALAPPDATA%\clancy\mods` (veya `clancy.exe` yanındaki `mods\`)
- **ReVive (VictoryX):** `%LOCALAPPDATA%\VictoryX\mods` (veya `revive-runtime.exe` yanındaki `mods\`)
- **VIctory:** `%LOCALAPPDATA%\victory\mods`

### ViceHook / ASI Yükleyiciler

1. `gta6_tr.dll` dosyasının uzantısını **`gta6_tr.asi`** olarak değiştirin.
2. Dosyayı ViceHook'un ASI / mod klasörüne bırakıp oyunu açın.

### PowerShell ile Hızlı Kurulum (VODKA `v0.9.0+` ve LARP)

ZIP dosyası `Downloads` klasöründeyse aşağıdaki komutla tek seferde açabilirsiniz:

```powershell
Expand-Archive "$env:USERPROFILE\Downloads\GTA6-Turkce-Yama.zip" "$env:LOCALAPPDATA\vodka\mods" -Force
# Eski VODKA / LARP sürümleri için:
# Expand-Archive "$env:USERPROFILE\Downloads\GTA6-Turkce-Yama.zip" "$env:LOCALAPPDATA\larp\mods" -Force
```

Oyun açıldıktan birkaç saniye sonra `mods` klasöründe `gta6_tr.log` dosyası oluşur. `CText::Get` 0 ms kancasının durumunu, yüklenen satır sayısını ve yamalanan bellek bloklarını buradan kontrol edebilirsiniz.

### Dosya Doğrulama (SHA-256 — `v1.2.0`)

İndirdiğiniz paketin orijinal ve değiştirilmemiş olduğunu PowerShell (`Get-FileHash`) veya Linux (`sha256sum`) üzerinden doğrulayabilirsiniz:

| Dosya | Platform | Boyut | SHA-256 |
| :--- | :--- | ---: | :--- |
| `GTA6-Turkce-Yama.zip` | Windows (Tek DLL) | 13.567.859 B | `222349165aa8835594f1fd4f923457ae9677a830d79d4b705bded6eababebc25` |
| `gta6_tr.dll` (`v4.0.0`) | Windows x64 (`+crt-static`) | 26.521.600 B | `5c9e58fee9797fb88512e43cca34da7478719b153abec151b4c3be162fb44020` |
| `GTA6-Turkce-Yama-PengVIn-Linux.zip` | Linux (PengVIn) | 14.298.892 B | `fa292915117200f38a0bf5c4d7dbe9c7ac8e37b8f4d572ef9c312cd1959f2a83` |
| `libgta6_tr.so` (`v4.0.0`) | Linux x86_64 (`glibc 2.34`) | 410.808 B | `eab3c91a80f194ba19460f2e0a53089c4cc403d2e5a1fda675c91feabedb01fe` |
| `GTA6-Turkce-Yama-Konsol-Overlay.zip` | PS5 / Xbox (OCR Overlay) | 13.416.735 B | `56a850ab1669a7fd689d154dc81768bb84970fdd624e5606955c6148388a73e3` |
| `gta6_tr.trbin` | Ortak Sözlük | 26.204.834 B | `ef7c82d606461ce0146212694a939208a6886d4e14eed13329c6e8e58468ff37` |

```powershell
Get-FileHash "$env:LOCALAPPDATA\vodka\mods\gta6_tr.dll" -Algorithm SHA256
```

---

## Kendi Çeviri Düzeltmelerinizi Ekleme (`custom_tr.json`)

Oyundaki belirli kelimeleri kendi tercihinize göre değiştirmek isterseniz `mods` klasörüne `custom_tr.json` dosyası ekleyebilirsiniz. Bu dosya en yüksek önceliğe sahiptir ve gömülü çevirilerin üzerine yazar:

```json
{
  "Settings": "Ayarlar",
  "Wasted": "Öldün",
  "Busted": "Yakalandın"
}
```

---

## Sık Sorulan Sorular

### GTA 6 Türkçe Yama ücretsiz ve güvenli mi?
Evet. Proje MIT lisansıyla tamamen ücretsiz ve açık kaynaklıdır. Windows ve Linux (PengVIn) yükleyicilerinin tüm kaynak kodu bu depodaki [`src/`](src/) dizinindedir (`src/tr.rs`, `src/win.rs`, `src/pengvin.rs`, `src/seh_scan.c`); kapalı `.exe` kurucu veya arka planda çalışan ek servis içermez.

### Orijinal oyun dosyalarım zarar görür mü, yamayı nasıl kaldırırım?
Oyun dosyalarına hiç yazma yapılmaz. Başlatıcıdan `gta6_tr.dll` modunu kapatmanız ya da `mods` klasöründen silmeniz yamayı tamamen kaldırmak için yeterlidir.

### Türkçe karakterlerde sorun çıkıyor mu?
Hayır. GTA VI yerel fontları `ç, ğ, ı, İ, ö, ş, ü` karakterlerinin hepsini desteklediği için harf bozulması yaşanmaz.

### FPS düşüşü veya takılma olur mu?
Olmaz. Çeviri tablosu oyun başlarken bir kez belleğe alınır (~52 ms), arka planda yalnızca metin bloğu işaretçileri güncellenir. Ekran kartına ek yük binmez.

### Görev veya ara sahne değişince altyazılar İngilizceye döner mi?
Hayır. `v4.0.0` ile gelen **0 ms `CText::Get` kancası** oyunun istediği her metni ekrana çizilmeden önce anında Türkçeleştirir; doğrudan `PRD0` okuyan bloklar için de arka plan güvenlik ağı devrede kalır.

### PS5 veya Xbox Series X|S konsollarda kullanabilir miyim?
Evet! Konsol dosyalarına dokunmadan çalışan [`GTA6-Turkce-Yama-Konsol-Overlay.zip`](../../releases/latest) paketimiz (`console_overlay/`) PS Remote Play, Xbox Remote Play, OBS veya HDMI Capture Card görüntüsünü Windows yerleşik OCR ile okuyup 450.175 satırlık çevrimdışı sözlükten canlı Türkçe altyazı olarak yansıtır.

### PengVIn (Linux) üzerinde GTA 6 Türkçe yama çalışıyor mu?
Evet — **PengVIn için yerel Linux ABI v1 (`libgta6_tr.so`) desteği sunan ilk ve tek GTA 6 Türkçe yamasıdır**. `GTA6-Turkce-Yama-PengVIn-Linux.zip` paketini PengVIn'in `[title] mods` dizinine çıkarmanız yeterlidir; `host->hooks.stage_entry` 0 ms kancası ve `glibc 2.34+` sayesinde SteamOS, Arch, CachyOS, Bazzite, Fedora ve Ubuntu 22.04+ dağıtımlarında doğrudan çalışır.

### Hatalı veya garip bir çeviri görürsem nereye bildirebilirim?
GitHub **Issues** sekmesinden hatalı satırı (mümkünse ekran görüntüsüyle) paylaşabilirsiniz. Bildirilen satırlar sonraki sürüme eklenir.

---

## Kaynak Koddan Derleme

Harici Rust bağımlılığı yoktur; Windows (`x86_64-pc-windows-msvc`) ve Linux (`x86_64-unknown-linux-gnu`) için doğrudan derlenir:

```powershell
# Windows (gta6_tr.dll — +crt-static aktif)
git clone https://github.com/vicdum/gta-6-turkce-yama.git
cd gta-6-turkce-yama
cargo build --release
```

```bash
# Linux — PengVIn ABI v1 (target/release/libgta6_tr.so)
cargo build --release
gcc -O2 -Wall -Wextra tests/pengvin_abi_test.c -o /tmp/pengvin_abi_test -ldl
/tmp/pengvin_abi_test target/release/libgta6_tr.so
```

Kendi `.tsv` veya `.json` çeviri dosyalarınızdan telifsiz `gta6_tr.trbin` paketi üretmek ve tek-DLL sürümü derlemek için:

```powershell
python tools\pack_release.py --inputs yol\ceviriler.tsv yol\menuler.json
cargo build --release --features embedded-pack
```

---

## English Overview — First Native PengVIn (Linux), Windows & Console GTA VI Localization Mod

**GTA 6 Turkish Localization (`gta-6-turkce-yama`)** is an open-source, standalone Rust runtime localization mod for **Grand Theft Auto VI** (**575,000+ game entries / 450,175 unique strings**) — and the **first native Linux PengVIn ABI v1 (`libgta6_tr.so`) localization mod**, alongside **Windows x64** (`.dll` / `.asi`) and **PS5 / Xbox Series X|S** offline screen-capture OCR overlay support across **PortWatch / AmericasLauncher**, **VODKA**, **vodka-rdna**, **victory-bogdy**, **larp-more-better**, **DarlingLucia**, **clancy-larp**, **ReVive**, **LarpCity**, **VIctory**, and **ViceHook**.

- **Hybrid 0 ms `CText::Get` Hook + `PRD0` Safety Net (`v4.0.0`):** Intercepts `CText::Get` (signature-scanned, chains cleanly with existing `E9` hooks) on both Windows and Linux PengVIn (`host->hooks.stage_entry` / `install_detour`) for zero-latency translation with zero English flash, while retaining the low-overhead `PRD0` memory scanner as an automatic fallback.
- **Linux (PengVIn — First Native Localization Mod):** Native `libgta6_tr.so` (`pengvin_mod_entry`, `glibc >= 2.34` for SteamOS, Arch, CachyOS, Bazzite, Fedora, Ubuntu 22.04+) packaged with `mod.toml`, `gta6_tr.trbin`, icon, and screenshots — live toggle under **Pause → Settings → PengVIn → Mods**.
- **Windows:** Single-file drop-in `gta6_tr.dll` with 575,000+ game entries (450,175 unique hash-indexed Turkish strings) embedded (1-click PortWatch auto-install compatible, statically linked MSVC CRT `+crt-static`).
- **PS5 / Xbox Series X|S (`console_overlay/`):** Zero-dependency offline screen-capture live subtitle overlay using built-in `Windows.Media.Ocr` + FNV-1a lookup against `gta6_tr.trbin` over PS Remote Play / Xbox Remote Play / HDMI Capture Card.
- Non-destructive runtime localization; never modifies `.rpf` archives or game binaries, and ships zero copyrighted English text.

---

## Sponsor

<a href="https://clou.tr" target="_blank" rel="noopener">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/sponsor-cloutr-dark.png">
    <source media="(prefers-color-scheme: light)" srcset="assets/sponsor-cloutr-light.png">
    <img alt="Bu projenin sponsoru Clou.TR — Türkiye merkezli hosting, sunucu ve alan adı" src="assets/sponsor-cloutr-dark.png" width="600">
  </picture>
</a>

Bu açık kaynak proje [Clou.TR](https://clou.tr) (Türkiye merkezli hosting, sunucu ve alan adı) desteğiyle sürdürülmektedir.

---

## Yasal Uyarı

Bu depo yalnızca açık kaynaklı bellek içi yerelleştirme yükleyicisini (Rust) ve paketleme betiğini barındırır. Rockstar Games veya Take-Two Interactive'e ait hiçbir oyun dosyası, çalıştırılabilir dosya, şifreleme anahtarı veya telifli İngilizce metin içermez ve dağıtmaz.

## Lisans

[MIT License](LICENSE)
