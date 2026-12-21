![GTA VI Türkçe Yama](assets/banner.png)

# GTA 6 Türkçe Yama — Windows + PengVIn (Linux) İçin İlk Yerel %100 Türkçe Altyazı ve Menü

[![Sürüm](https://img.shields.io/github/v/release/vicdum/gta-6-turkce-yama?label=Sürüm&color=2ea44f&style=flat-square)](../../releases/latest)
[![Toplam İndirme](https://img.shields.io/github/downloads/vicdum/gta-6-turkce-yama/total?label=%C4%B0ndirme&color=16a34a&style=flat-square)](../../releases/latest)
[![Yükleyici](https://img.shields.io/badge/Yükleyici-v3.7.2%20Rust%20DLL%20%2B%20.so-d97706?style=flat-square)](../../releases/latest)
[![PengVIn](https://img.shields.io/badge/PengVIn%20Linux-İlk%20Yerel%20ABI%20v1%20Modu-0ea5e9?style=flat-square)](#pengvin-linux--yerel-so-mod-paketi)
[![Kapsam](https://img.shields.io/badge/Satır-450.175%20Benzersiz%20(%25100)-2563eb?style=flat-square)](#çeviri-kapsamı)
[![Uyumluluk](https://img.shields.io/badge/Başlatıcı-PengVIn%20|%20PortWatch%20|%20VODKA%20|%20victory--bogdy%20|%20LARP%20|%20ReVive-6d28d9?style=flat-square)](#gta-6-türkçe-yama-nasıl-kurulur)
[![Web Sayfası](https://img.shields.io/badge/Web-GitHub%20Pages-db2777?style=flat-square)](https://vicdum.github.io/gta-6-turkce-yama/)
[![Sponsor Clou.TR](assets/sponsor-cloutr.png)](https://clou.tr)
[![Lisans](https://img.shields.io/badge/Lisans-MIT-64748b?style=flat-square)](LICENSE)

Grand Theft Auto VI (GTA 6 / GTA VI) için açık kaynaklı, ücretsiz ve sansürsüz Türkçe yama — aynı zamanda **Linux üzerindeki PengVIn portu için yerel ABI v1 (`libgta6_tr.so`) desteği sunan ilk ve tek Türkçe yama**. Kurulum sihirbazı (`.exe`) çalıştırmaz, oyunun `.rpf` arşivlerini veya çalıştırılabilir dosyalarını değiştirmez. Tüm menüler, ayar açıklamaları, arayüz metinleri, hikaye görevleri ve açık dünya altyazıları **Windows**'ta tek bir `gta6_tr.dll`, **Linux (PengVIn)**'da ise yerel `libgta6_tr.so` modülü üzerinden oyun çalışırken bellekte Türkçeleştirilir.

> **Linux / PengVIn Kullanıcıları:** PengVIn'de Wine veya ek çeviri katmanı olmadan doğrudan yerel `.so` olarak çalışan ilk GTA VI Türkçe yamasıdır. `glibc 2.34+` uyumludur (SteamOS / Steam Deck, Arch, CachyOS, Bazzite, Fedora, Ubuntu 22.04+) ve oyun içinde **Duraklat → Ayarlar → PengVIn → Mods** menüsünden canlı açılıp kapatılabilir.

**Web sayfası ve kurulum rehberi:** [vicdum.github.io/gta-6-turkce-yama](https://vicdum.github.io/gta-6-turkce-yama/)  
**İndirme:** Windows için PortWatch / AmericasLauncher üzerinden tek tıkla kurabilir ya da [Releases](../../releases/latest) sayfasından `GTA6-Turkce-Yama.zip` (~13 MB) paketini indirebilirsiniz. **Linux / PengVIn** kullanıcıları için aynı sürümde hazır `GTA6-Turkce-Yama-PengVIn-Linux.zip` (~13,6 MB) paketi yer alır.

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
| QA Düzeltmeleri ve Eksik Görev/Diyaloglar | Oyun içi test düzeltmeleri, kaymış satır onarımları, BuckMe bankacılık arayüzü ve Vücut Şekli rehberleri | 1.350+ | v1.1.0 |
| **Toplam** | **Tüm oyun (~575.000+ toplam oyun girdisi)** | **450.175** | **%100** |

---

## Teknik Yapı ve Diğer Yamalardan Farkı

Piyasadaki çoğu GTA 6 Türkçe yaması ya kapalı kaynaklı `.exe` kurucularla gelir ya da `winmm.dll` proxy'si / `.rpf` dosya değişimi gerektirir. Bu projede farklı bir yol izlendi:

- **Windows'ta tek dosya (`gta6_tr.dll`), Linux'ta yerel PengVIn modu (`libgta6_tr.so`):** Windows sürümünde 450.175 satırlık çeviri sözlüğü 64-bit FNV-1a hash indeksli paket olarak doğrudan DLL içine gömülüdür. Linux'ta ise PengVIn'in yerel mod ABI'sine (`pengvin_mod_entry`, `glibc >= 2.34`) uyumlu `libgta6_tr.so` ve `gta6_tr.trbin` tek paket klasöründe gelir.
- **Sıfır dosya müdahalesi:** Orijinal `.rpf` ve `.exe` dosyalarına dokunulmaz. Başlatıcıdan modu kapattığınızda (PengVIn'de oyun içi **Ayarlar → PengVIn → Mods** üzerinden bile) veya dosyayı kaldırdığınızda oyun hemen İngilizce haline döner.
- **Tüm Windows ve Linux başlatıcılarıyla uyumlu:** **PengVIn (Linux — yerel `.so`)**, VODKA, PortWatch / AmericasLauncher, LARP / CNF-Larp / LarpCity, VIctory ve ViceHook (`.asi`) altında doğrudan çalışır.
- **Ek kütüphane istemez:** Saf Rust ile (harici crate olmadan) derlenir. Windows'ta statik CRT (`+crt-static`) kullanır (`VCRUNTIME140.dll` istemez), Linux'ta `ubuntu-22.04` üzerinde derlenerek `glibc 2.34` uyumluluğu sunar (SteamOS, Arch, CachyOS, Bazzite, Fedora, Ubuntu 22.04+).
- **Hızlı açılış ve sıfır CPU yükü:** Sözlük açılışta yaklaşık 50 ms içinde tek bir bitişik bellek bloğuna yüklenir. `v3.7.0` sürümündeki 1 GiB sıcak dilim odaklı tarayıcı, sıfır sistem çağrılı SEH / `run_guarded` yuva kontrolü ve 25 ms sıcak yoklama döngüsü sayesinde yeni yüklenen ara sahne ve diyalog blokları ~19 ms içinde yakalanır; sıfır first-chance bellek uyarısı üretir ve FPS üzerinde ölçülebilir bir etkisi yoktur.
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

> `libgta6_tr.so`, PengVIn ABI v1 (`pengvin_mod_entry`) ile yerel olarak çalışır; bellek taramasını Vulkan birleşik bellek (`/dev/dri/renderD*`, `/dev/nvidia*`), `/memfd:` ve `/dmabuf:` bölgelerinde korumalı okuma (`host->memory_ext.run_guarded`), yazmaları ise VRAM tutarlılık katmanı (`host->memory.write`) üzerinden yapar. Mod günlüğü `mods/.pengvin/logs/gta6-turkce-yama.log` konumunda oluşur.

### VODKA (`skuza-oss/vodka`)

1. Oyunu kapatın ve [Releases](../../releases/latest) sayfasından `GTA6-Turkce-Yama.zip` dosyasını indirin.
2. VODKA'da **Mods -> Open folder** yolunu izleyin (`%LOCALAPPDATA%\larp\mods`).
3. ZIP içindeki **`gta6_tr.dll`** dosyasını bu klasöre atın.
4. VODKA'ya dönüp **Refresh** yapın, `gta6_tr.dll` modunu aktif edin ve oyunu başlatın.

> **VODKA `v0.8.x` / AmericasLauncher Notu:** `%LOCALAPPDATA%\larp\mods` klasöründe olmasına rağmen oyun İngilizce açılırsa (başlatıcı `LARP_MODS_DIR` değişkenini aktarmadıysa), `gta6_tr.dll` dosyasını doğrudan `vodka.exe`'nin yanındaki `mods` klasörüne de kopyalayın (ör. `%LOCALAPPDATA%\AmericasLauncher\sources\vodka\target\release\mods\gta6_tr.dll`). VODKA bu klasörü her açılışta otomatik tarar.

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

### PowerShell ile Hızlı Kurulum (VODKA ve LARP)

ZIP dosyası `Downloads` klasöründeyse aşağıdaki komutla tek seferde açabilirsiniz:

```powershell
Expand-Archive "$env:USERPROFILE\Downloads\GTA6-Turkce-Yama.zip" "$env:LOCALAPPDATA\larp\mods" -Force
```

Oyun açıldıktan birkaç saniye sonra `mods` klasöründe `gta6_tr.log` dosyası oluşur. Yüklenen satır sayısını ve yamalanan bellek bloklarını buradan kontrol edebilirsiniz.

### Dosya Doğrulama (SHA-256 — `v1.1.2`)

İndirdiğiniz paketin orijinal ve değiştirilmemiş olduğunu PowerShell (`Get-FileHash`) veya Linux (`sha256sum`) üzerinden doğrulayabilirsiniz:

| Dosya | Platform | Boyut | SHA-256 |
| :--- | :--- | ---: | :--- |
| `GTA6-Turkce-Yama.zip` | Windows (Tek DLL) | 13.566.325 B | `ebdf44db2002ea0a1fa0711b32e45fbc15efd20a3a06a2509b5e13d7e69732de` |
| `gta6_tr.dll` (`v3.7.2`) | Windows x64 (`+crt-static`) | 26.518.016 B | `d931b4d248977dbeeb6b6829c93ec426e9db1cc6f1f1bb19f0c6b63ac827c981` |
| `GTA6-Turkce-Yama-PengVIn-Linux.zip` | Linux (PengVIn) | 14.297.840 B | `fa3862d52635b30147587f964171be4fb143bf07161dbdf8f9142112a0a68711` |
| `libgta6_tr.so` (`v3.7.2`) | Linux x86_64 (`glibc 2.34`) | 407.136 B | `5be8bf0123d8012db95baba47c077479f3e0b6c1d2eb6ca1fb636c257e23e743` |
| `gta6_tr.trbin` | Ortak Sözlük | 26.206.019 B | `17a98deba0737efd64c3ddb0aadac4695dbe0149d5200d5b252cd0f3019a1c72` |

```powershell
Get-FileHash "$env:LOCALAPPDATA\larp\mods\gta6_tr.dll" -Algorithm SHA256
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
Hayır. `v3.7.0` yükleyicisi, oyunun akış (streaming) belleğinde aynı yuvaya yeni bir görev veya telefon konuşması bloğu geldiğinde (`REUSED_SLOT`) 25 ms içinde bunu algılayıp sıfır sistem çağrılı okuma ile tekrar Türkçeleştirir.

### PengVIn (Linux) üzerinde GTA 6 Türkçe yama çalışıyor mu?
Evet — **PengVIn için yerel Linux ABI v1 (`libgta6_tr.so`) desteği sunan ilk ve tek GTA 6 Türkçe yamasıdır**. `GTA6-Turkce-Yama-PengVIn-Linux.zip` paketini PengVIn'in `[title] mods` dizinine çıkarmanız yeterlidir; `glibc 2.34+` sayesinde SteamOS, Arch, CachyOS, Bazzite, Fedora ve Ubuntu 22.04+ dağıtımlarında doğrudan çalışır.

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

## English Overview — First Native PengVIn (Linux) & Windows GTA VI Localization Mod

**GTA 6 Turkish Localization (`gta-6-turkce-yama`)** is an open-source, standalone Rust runtime localization mod for **Grand Theft Auto VI** — and the **first native Linux PengVIn ABI v1 (`libgta6_tr.so`) localization mod**, alongside full **Windows x64** (`.dll` / `.asi`) support across **PortWatch / AmericasLauncher**, **VODKA**, **vodka-rdna**, **victory-bogdy**, **larp-more-better**, **DarlingLucia**, **clancy-larp**, **ReVive**, **LarpCity**, **VIctory**, and **ViceHook**.

- **Linux (PengVIn — First Native Localization Mod):** Native `libgta6_tr.so` (`pengvin_mod_entry`, `glibc >= 2.34` for SteamOS, Arch, CachyOS, Bazzite, Fedora, Ubuntu 22.04+) packaged with `mod.toml`, `gta6_tr.trbin`, icon, and screenshots — uses `host->memory_ext.run_guarded`, VRAM-coherent `host->memory.write`, and live toggle under **Pause → Settings → PengVIn → Mods**.
- **Windows:** Single-file drop-in `gta6_tr.dll` with 450,175 hash-indexed Turkish entries embedded (1-click PortWatch auto-install compatible).
- Non-destructive runtime `PRD0` memory patching; never modifies `.rpf` archives or game binaries.
- Zero external Rust crates; statically linked MSVC CRT (`+crt-static`) on Windows and clean `ubuntu-22.04` CI builds on Linux.
- Fast startup (~50 ms) and 1 GiB hot-slab scanner + zero-syscall SEH / guarded slot tracker (`v3.7.0`, ~19 ms scans, 25 ms hot polling, zero first-chance AVs).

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
