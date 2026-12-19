![GTA VI Türkçe Yama](assets/banner.png)

# GTA 6 Türkçe Yama (Grand Theft Auto VI Türkçe Altyazı ve Menü)

[![Sürüm](https://img.shields.io/github/v/release/vicdum/gta-6-turkce-yama?label=Sürüm&color=2ea44f&style=flat-square)](../../releases/latest)
[![Yükleyici](https://img.shields.io/badge/Yükleyici-v3.6.2%20Rust%20DLL-d97706?style=flat-square)](../../releases/latest)
[![Kapsam](https://img.shields.io/badge/Satır-450.175%20Benzersiz%20(%25100)-2563eb?style=flat-square)](#çeviri-kapsamı)
[![Uyumluluk](https://img.shields.io/badge/Başlatıcı-PortWatch%20|%20VODKA%20|%20LARP%20|%20VIctory%20|%20ViceHook-6d28d9?style=flat-square)](#gta-6-türkçe-yama-nasıl-kurulur)
[![Web Sayfası](https://img.shields.io/badge/Web-GitHub%20Pages-db2777?style=flat-square)](https://vicdum.github.io/gta-6-turkce-yama/)
[![Sponsor Clou.TR](assets/sponsor-cloutr.png)](https://clou.tr)
[![Lisans](https://img.shields.io/badge/Lisans-MIT-64748b?style=flat-square)](LICENSE)

Grand Theft Auto VI (GTA 6 / GTA VI) için açık kaynaklı, ücretsiz ve sansürsüz Türkçe yama. Kurulum sihirbazı (`.exe`) çalıştırmaz, oyunun `.rpf` arşivlerini veya çalıştırılabilir dosyalarını değiştirmez. Tüm menüler, ayar açıklamaları, arayüz metinleri, hikaye görevleri ve açık dünya altyazıları tek bir `gta6_tr.dll` dosyası üzerinden oyun çalışırken bellekte Türkçeleştirilir.

**Web sayfası ve kurulum rehberi:** [vicdum.github.io/gta-6-turkce-yama](https://vicdum.github.io/gta-6-turkce-yama/)  
**İndirme:** PortWatch / AmericasLauncher üzerinden tek tıkla kurabilir ya da [Releases](../../releases/latest) sayfasından `GTA6-Turkce-Yama.zip` (~13 MB) paketini indirip içindeki tek dosya olan `gta6_tr.dll`'yi `mods` klasörüne bırakabilirsiniz.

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
| QA Düzeltmeleri ve Eksik Görev/Diyaloglar | Oyun içi test düzeltmeleri, kaymış satır onarımları, BuckMe bankacılık arayüzü ve Vücut Şekli rehberleri | 1.214+ | v1.0.7 |
| **Toplam** | **Tüm oyun (~575.000+ toplam oyun girdisi)** | **450.175** | **%100** |

---

## Teknik Yapı ve Diğer Yamalardan Farkı

Piyasadaki çoğu GTA 6 Türkçe yaması ya kapalı kaynaklı `.exe` kurucularla gelir ya da `winmm.dll` proxy'si / `.rpf` dosya değişimi gerektirir. Bu projede farklı bir yol izlendi:

- **Tek dosya (`gta6_tr.dll`):** 450.175 satırlık çeviri sözlüğü, 64-bit FNV-1a hash indeksli ikili paket olarak doğrudan DLL içine gömülüdür. Ek veri dosyası, font yaması veya ayrı kurulum aracı gerekmez.
- **Sıfır dosya müdahalesi:** Orijinal `.rpf` ve `.exe` dosyalarına dokunulmaz. Başlatıcıdan modu kapattığınızda veya `gta6_tr.dll`'yi sildiğinizde oyun hemen İngilizce haline döner.
- **Tüm başlatıcılarla uyumlu:** VODKA, PortWatch / AmericasLauncher, LARP / CNF-Larp / LarpCity, VIctory ve ViceHook (`.asi`) altında doğrudan `mods` klasöründen çalışır.
- **Ek kütüphane istemez:** Saf Rust ile (harici crate olmadan) ve statik CRT (`+crt-static`) ile derlenir. `VCRUNTIME140.dll` veya Visual C++ Redistributable eksikliği hatası vermez; 64-bit Windows 10/11 sistemlerde doğrudan açılır.
- **Hızlı açılış ve sıfır CPU yükü:** Sözlük açılışta yaklaşık 50 ms içinde tek bir bitişik bellek bloğuna yüklenir. `v3.6.2` sürümündeki toplu bellek yamalayıcısı ve XMem öncelikli SEH tarayıcısı tüm E-çekirdekler üzerinde çalışır; dev GPU/shader önbellek eşlemelerini atlayarak oyun açıldığı anda tüm menü ve altyazıları milisaniyeler içinde Türkçeleştirir ve sıfır first-chance bellek uyarısı üretir. FPS üzerinde ölçülebilir bir etkisi yoktur.
- **Türkçe karakterler:** GTA VI'nın kendi fontları `ç, ğ, ı, İ, ö, ş, ü` harflerinin tamamını yerel olarak destekler; bozuk harf veya kutucuk çıkmaz.

---

## GTA 6 Türkçe Yama Nasıl Kurulur?

### PortWatch / AmericasLauncher (Tek Tık Otomatik Kurulum)

PortWatch kataloğundan **GTAVI Turkce Yama** sayfasını açıp **Install / Yükle** butonuna tıklamanız yeterlidir. Paket otomatik olarak seçili başlatıcının `mods` klasörüne kurulur.

> Daha önce eski bir sürümü elle kopyaladıysanız AmericasLauncher mevcut dosyanın üzerine yazmaz; güncellemeden önce `mods` klasöründeki eski `gta6_tr.dll` (ve varsa `gta6_tr.trbin`) dosyasını silip tekrar kurun.

### VODKA (`skuza-oss/vodka`)

1. Oyunu kapatın ve [Releases](../../releases/latest) sayfasından `GTA6-Turkce-Yama.zip` dosyasını indirin.
2. VODKA'da **Mods -> Open folder** yolunu izleyin (`%LOCALAPPDATA%\larp\mods`).
3. ZIP içindeki **`gta6_tr.dll`** dosyasını bu klasöre atın.
4. VODKA'ya dönüp **Refresh** yapın, `gta6_tr.dll` modunu aktif edin ve oyunu başlatın.

> **VODKA `v0.8.x` / AmericasLauncher Notu:** `%LOCALAPPDATA%\larp\mods` klasöründe olmasına rağmen oyun İngilizce açılırsa (başlatıcı `LARP_MODS_DIR` değişkenini aktarmadıysa), `gta6_tr.dll` dosyasını doğrudan `vodka.exe`'nin yanındaki `mods` klasörüne de kopyalayın (ör. `%LOCALAPPDATA%\AmericasLauncher\sources\vodka\target\release\mods\gta6_tr.dll`). VODKA bu klasörü her açılışta otomatik tarar.

### LARP / CNF-Larp / LarpCity

1. `Win + R` ile `%LOCALAPPDATA%\larp\mods` klasörünü açın (yoksa oluşturun).
2. **`gta6_tr.dll`** dosyasını bu klasöre kopyalayın.
3. Özel mod klasörü kullanıyorsanız `LARP_MODS_DIR` değişkenini o klasöre yönlendirin (`LARP_NO_MODS=1` olmamalıdır).

### VIctory

1. `Win + R` ile `%LOCALAPPDATA%\victory\mods` klasörünü açın.
2. **`gta6_tr.dll`** dosyasını kopyalayıp oyunu başlatın.

### ViceHook / ASI Yükleyiciler

1. `gta6_tr.dll` dosyasının uzantısını **`gta6_tr.asi`** olarak değiştirin.
2. Dosyayı ViceHook'un ASI / mod klasörüne bırakıp oyunu açın.

### PowerShell ile Hızlı Kurulum (VODKA ve LARP)

ZIP dosyası `Downloads` klasöründeyse aşağıdaki komutla tek seferde açabilirsiniz:

```powershell
Expand-Archive "$env:USERPROFILE\Downloads\GTA6-Turkce-Yama.zip" "$env:LOCALAPPDATA\larp\mods" -Force
```

Oyun açıldıktan birkaç saniye sonra `mods` klasöründe `gta6_tr.log` dosyası oluşur. Yüklenen satır sayısını ve yamalanan bellek bloklarını buradan kontrol edebilirsiniz.

### Dosya Doğrulama (SHA-256 — `v1.0.9`)

İndirdiğiniz paketin orijinal ve değiştirilmemiş olduğunu PowerShell üzerinden `Get-FileHash` ile doğrulayabilirsiniz:

| Dosya | Boyut | SHA-256 |
| :--- | ---: | :--- |
| `GTA6-Turkce-Yama.zip` | 13.562.795 B | `0a471def4ab11fffcbcd9c48aa8492e26b312bbe284bbc92f956109beee35417` |
| `gta6_tr.dll` (`v3.6.2`) | 26.511.360 B | `35e070f45fa3991e7c173f49589349cf3c245038e5755e7d1b77823ff7fb4826` |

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
Evet. Proje MIT lisansıyla tamamen ücretsiz ve açık kaynaklıdır. `gta6_tr.dll` dosyasının tüm kaynak kodu bu depodaki [`src/lib.rs`](src/lib.rs) dosyasındadır; kapalı `.exe` kurucu veya arka planda çalışan ek servis içermez.

### Orijinal oyun dosyalarım zarar görür mü, yamayı nasıl kaldırırım?
Oyun dosyalarına hiç yazma yapılmaz. Başlatıcıdan `gta6_tr.dll` modunu kapatmanız ya da `mods` klasöründen silmeniz yamayı tamamen kaldırmak için yeterlidir.

### Türkçe karakterlerde sorun çıkıyor mu?
Hayır. GTA VI yerel fontları `ç, ğ, ı, İ, ö, ş, ü` karakterlerinin hepsini desteklediği için harf bozulması yaşanmaz.

### FPS düşüşü veya takılma olur mu?
Olmaz. Çeviri tablosu oyun başlarken bir kez belleğe alınır (~52 ms), arka planda yalnızca metin bloğu işaretçileri güncellenir. Ekran kartına ek yük binmez.

### Görev veya ara sahne değişince altyazılar İngilizceye döner mi?
Hayır. Yükleyici, oyunun akış (streaming) belleğinde aynı yuvaya yeni bir görev veya telefon konuşması bloğu geldiğinde (`REUSED_SLOT`) 100 ms içinde bunu algılayıp tekrar Türkçeleştirir.

### Hatalı veya garip bir çeviri görürsem nereye bildirebilirim?
GitHub **Issues** sekmesinden hatalı satırı (mümkünse ekran görüntüsüyle) paylaşabilirsiniz. Bildirilen satırlar sonraki sürüme eklenir.

---

## Kaynak Koddan Derleme

Sadece Rust (`x86_64-pc-windows-msvc`) kurulu olması yeterlidir; harici bağımlılık yoktur:

```powershell
git clone https://github.com/vicdum/gta-6-turkce-yama.git
cd gta-6-turkce-yama
cargo build --release
```

Derlenen dosya `target\release\gta6_tr.dll` konumunda oluşur (`.cargo/config.toml` ile `+crt-static` aktiftir).

Kendi `.tsv` veya `.json` çeviri dosyalarınızdan telifsiz `gta6_tr.trbin` paketi üretmek ve tek-DLL sürümü derlemek için:

```powershell
python tools\pack_release.py --inputs yol\ceviriler.tsv yol\menuler.json
cargo build --release --features embedded-pack
```

---

## English Overview

**GTA 6 Turkish Localization (`gta-6-turkce-yama`)** is an open-source, standalone Rust runtime localization DLL (`.dll` / `.asi`) for **Grand Theft Auto VI** on Windows x64 compatibility layers (**PortWatch / AmericasLauncher**, **VODKA**, **LARP / CNF-Larp / LarpCity**, **VIctory**, and **ViceHook**).

- Single-file drop-in `gta6_tr.dll` with 450,175 hash-indexed Turkish entries embedded (1-click PortWatch auto-install compatible).
- Non-destructive runtime `PRD0` memory patching; never modifies `.rpf` archives or game binaries.
- Zero external Rust crates and statically linked MSVC CRT (`+crt-static`) for out-of-the-box compatibility across Windows 10/11 x64.
- Fast startup (~50 ms) and XMem-prioritized SEH scanner + bulk patcher (`v3.6.2`, zero first-chance AVs, skips multi-GB GPU/shader cache views) for instant subtitle and menu patching.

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
