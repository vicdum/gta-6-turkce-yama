![GTA VI Türkçe Yama](assets/banner.png)

# GTA 6 Türkçe Yama — Grand Theft Auto VI Türkçe Altyazı & Menü Yaması

[![Durum](https://img.shields.io/badge/Durum-%25100%20Tamamlandı%20(v1.0.2)-brightgreen?style=flat-square)](../../releases/latest)
[![Sürüm](https://img.shields.io/badge/Yükleyici-v3.2%20(Tek%20DLL%20%E2%80%A2%20Saf%20Rust)-orange?style=flat-square)](../../releases/latest)
[![Çeviri](https://img.shields.io/badge/Çeviri-448.961%20Benzersiz%20Satır%20(47%20ms)-informational?style=flat-square)](#çeviri-ilerleme-durumu)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-blue?style=flat-square)](#hızlı-kurulum-her-başlatıcı-için)
[![Başlatıcılar](https://img.shields.io/badge/Uyumlu-PortWatch%20%E2%80%A2%20VODKA%20%E2%80%A2%20LARP%20%E2%80%A2%20VIctory%20%E2%80%A2%20ViceHook-6f42c1?style=flat-square)](#hızlı-kurulum-her-başlatıcı-için)
[![Türkçe Karakter](https://img.shields.io/badge/Türkçe%20Font-ç%20ğ%20ı%20İ%20ö%20ş%20ü%20%E2%9C%93-success?style=flat-square)](#neden-bu-gta-6-türkçe-yama)
[![Lisans](https://img.shields.io/badge/Lisans-MIT-lightgrey?style=flat-square)](LICENSE)

**Grand Theft Auto VI (GTA 6 / GTA VI)** için **ücretsiz**, **%100 açık kaynaklı**, **kapalı `.exe` kurulum sihirbazı olmadan**, **orijinal `.rpf` ve `.exe` dosyalarına hiç dokunmadan** çalışan, **sansürsüz** ve **yüksek hızlı** Türkçe Yama (Menü, Arayüz ve Altyazı) projesi.

> **Hemen İndir:** **PortWatch / AmericasLauncher** üzerinden tek tıkla otomatik kurabilir veya **[Releases](../../releases)** sayfasından `GTA6-Turkce-Yama.zip` dosyasını indirip içindeki **TEK dosyayı (`gta6_tr.dll`)** başlatıcınızın `mods` klasörüne atabilirsiniz!

---

## Çeviri İlerleme Durumu

| Aşama | Kapsam | Benzersiz Satır | Durum |
| :--- | :--- | :---: | :---: |
| **Menü & Ayarlar** | Ana Menü, Duraklatma (Pause) Menüsü, Tüm Ayarlar & Açıklamalar, Kayıt/Yükleme Diyalogları | **817** | ✅ **%100 Tamamlandı** |
| **Aşama 1 — Arayüz & Sistem (`stage1_ui`)** | Tüm HUD, Görev Hedefleri, İpuçları, Silah/Araç/Eşya Açıklamaları, Telefon Uygulamaları | **23.436** | ✅ **%100 Tamamlandı** |
| **Aşama 2 — Ana Hikaye (`stage2_story`)** | Hikaye Modu Görev Diyalogları & Ara Sahne Altyazıları (Jason & Lucia) | **200.089** | ✅ **%100 Tamamlandı** |
| **Aşama 3 — Açık Dünya (`stage3_world`)** | NPC Diyalogları, VCPD Polis Telsizi, Sosyal Medya (WAiNK) & Mini Oyunlar | **224.619** | ✅ **%100 Tamamlandı** |
| **GENEL TOPLAM (`v1.0.2`)** | **Tüm Oyun (~575.000+ toplam oyun girdisi)** | **449.000+** | ✅ **%100 YAYINDA** |

> **`v1.0.2` Topluluk QA Düzeltmeleri + Hızlı Telefon/Ara Sahne Tarayıcısı (`v3.2`) Yayında!** Tüm **449.000+** benzersiz çeviri doğrudan tek bir **`gta6_tr.dll`** dosyasına gömülüdür (indirme paketi: `~13 MB` ZIP, `0` etiket hatası, `0` hash çakışması) ve PortWatch / AmericasLauncher üzerinden tek tıkla otomatik kurulur!

---

## Neden Bu GTA 6 Türkçe Yama?

| Özellik | Bu Proje (`gta-6-turkce-yama`) | Klasik Kapalı `.exe` / Proxy Yamalar |
| :--- | :--- | :--- |
| **Açık Kaynak & Güvenlik** | ✅ **%100 açık kaynak saf Rust** (`0` harici crate) + GitHub Actions şeffaf derleme | ⚠️ Kapalı kurulum `.exe`'leri veya ek bağımlılıklar |
| **Başlatıcı Desteği** | ✅ **VODKA, LARP / CNF-Larp, VIctory, ViceHook** — tüm başlatıcılarla doğrudan `mods` klasöründen çalışır | ⚠️ Genellikle tek başlatıcıya veya `winmm.dll` proxy'sine bağlı |
| **Oyun Dosyalarına Etki** | ✅ **Sıfır `.rpf` / `.exe` değişikliği** — tek tıkla aç/kapa, oyun bozulmaz | ⚠️ RPF yeniden paketleme veya oyun dizinine DLL kopyalama |
| **Çeviri Kalitesi & Üslup** | ✅ **Kayıpsız 27B model (Gemma 3 27B BF16)** + özel GTA VI sansürsüz argo, deyim ve karakter rehberi | ⚠️ Küçük/sıkıştırılmış model hataları veya sansürlü/yapay dublaj |
| **Türkçe Karakterler** | ✅ **`ç, ğ, ı, İ, ö, ş, ü` tam destek** — oyunun yerel fontlarıyla sıfır kutucuk (`□`) | ✅ / ⚠️ Değişken |
| **Hız & Performans** | ✅ **<50 ms açılış, 0 FPS kaybı** — 64-bit FNV-1a hash indeksli tek bitişik bellek arenası (`.trbin`) | ⚠️ Yüksek RAM veya yavaş metin taraması |
| **PC Uyumluluğu** | ✅ **Statik CRT (`+crt-static`)** — `VCRUNTIME140.dll` gerektirmez, her Windows 10/11 x64 PC'de çalışır | ⚠️ Eksik VC++ Redistributable hatası riski |

---

## Hızlı Kurulum (Her Başlatıcı İçin)

**PortWatch / AmericasLauncher** kullanıyorsanız mod sayfasından doğrudan **Install / Yükle** butonuna basarak tek tıkla otomatik kurabilirsiniz.

Manuel kurulum için **[Releases](../../releases)** sayfasından **`GTA6-Turkce-Yama.zip`** dosyasını indirin ve oyunu kapatın. ZIP içindeki tek mod dosyası **`gta6_tr.dll`**'dir *(tüm çeviri paketi içine gömülüdür, ek dosya gerekmez)*.

### 1. VODKA (`skuza-oss/vodka`) ile Kurulum (En Kolay)
1. VODKA başlatıcısını açın → sol menüden **Mods** sekmesine girin → **Open folder** butonuna tıklayın. *(Klasör yolu: `%LOCALAPPDATA%\larp\mods`)*
2. ZIP içindeki **`gta6_tr.dll`** dosyasını bu klasöre sürükleyip bırakın.
3. VODKA'ya dönüp listeyi yenileyin (**Refresh**), **`gta6_tr.dll`** modunu etkinleştirin ve oyunu başlatın.

### 2. LARP / CNF-Larp / LarpCity ile Kurulum
1. Klavyeden **`Win + R`** tuşlarına basın, `%LOCALAPPDATA%\larp\mods` yazıp **Enter**'a basın *(klasör yoksa oluşturun)*.
2. **`gta6_tr.dll`** dosyasını bu klasöre kopyalayın.
3. *(İsteğe bağlı komut satırı)* Özel bir mod klasörü kullanıyorsanız `LARP_MODS_DIR` ortam değişkenine bu klasörü göstermeniz yeterlidir (`LARP_NO_MODS=1` ayarlı olmamalıdır).
4. Oyunu LARP üzerinden başlatın — yama otomatik aktif olur.

### 3. VIctory ile Kurulum
1. **`Win + R`** → `%LOCALAPPDATA%\victory\mods` yazıp **Enter**'a basın.
2. **`gta6_tr.dll`** dosyasını bu klasöre kopyalayın.
3. Oyunu VIctory üzerinden başlatın.

### 4. ViceHook / ASI Yükleyiciler ile Kurulum
1. **`gta6_tr.dll`** dosyasının adını **`gta6_tr.asi`** olarak değiştirin *(aynı dosya, sadece `.asi` uzantısı)*.
2. **`gta6_tr.asi`** dosyasını ViceHook'un mod / ASI klasörüne bırakın.
3. Oyunu başlatın.

### Tek Satırlık PowerShell Kurulumu (VODKA & LARP için)
ZIP'i `İndirilenler` (`Downloads`) klasörüne indirdiyseniz PowerShell'e şu komutu yapıştırmanız yeterli:
```powershell
Expand-Archive "$env:USERPROFILE\Downloads\GTA6-Turkce-Yama.zip" "$env:LOCALAPPDATA\larp\mods" -Force
```

> **Çalıştığını Nasıl Anlarım?** Oyun açıldıktan 2–3 saniye sonra `mods` klasöründe **`gta6_tr.log`** dosyası oluşur. İçinde kaç bin satırın yüklendiği ve canlı bellekte hangi menü/altyazı bloklarının çevrildiği yazar.

---

## Kendi Çeviri Düzeltmeni Ekle (`custom_tr.json`)

Herhangi bir kelimenin veya satırın çevirisini kendi zevkinize göre değiştirmek için `mods` klasörüne **`custom_tr.json`** bırakabilirsiniz (en yüksek önceliğe sahiptir, `.trbin` dosyasını yeniden oluşturmanız gerekmez):

```json
{
  "Settings": "Ayarlar",
  "Wasted": "Öldün",
  "Busted": "Yakalandın"
}
```

---

## Sıkça Sorulan Sorular (SSS)

<details>
<summary><b>GTA 6 Türkçe Yama ücretsiz ve güvenli mi? Virüs uyarısı verir mi?</b></summary>
Tamamen ücretsiz ve MIT lisanslı açık kaynak bir projedir. Kapalı kaynak <code>.exe</code> kurulum sihirbazı yoktur. <code>gta6_tr.dll</code> dosyasının tüm kaynak kodu (<code>src/lib.rs</code>) bu repoda açıktır ve GitHub Actions üzerinde şeffaf biçimde derlenir. Dileyen herkes <code>cargo build --release</code> ile kendi bilgisayarında 10 saniyede derleyebilir.
</details>

<details>
<summary><b>Türkçe karakterlerde (ç, ğ, ı, İ, ö, ş, ü) kutucuk veya bozulma oluyor mu?</b></summary>
Hayır. GTA VI'nın yerel fontları tüm Türkçe karakterleri eksiksiz destekler; ek font yamasına gerek yoktur.
</details>

<details>
<summary><b>Orijinal oyun dosyalarım (.rpf / .exe) bozulur mu? Yamayı nasıl kaldırırım?</b></summary>
Orijinal oyun dosyalarına tek bir bayt bile dokunulmaz. Yamayı kaldırmak için başlatıcıdan <code>gta6_tr.dll</code> tikini kapatmanız veya <code>mods</code> klasöründen <code>gta6_tr.dll</code> dosyasını silmeniz yeterlidir.
</details>

<details>
<summary><b>FPS düşüşü, kasma veya takılma yapar mı?</b></summary>
Hayır. Çeviri paketi oyun açılışında tek seferde (~25–80 ms) belleğe yüklenir ve oyun içi metin işaretçileri arka planda çok hafif bir taramayla güncellenir. GPU'ya veya kare hızına hiçbir etkisi yoktur.
</details>

<details>
<summary><b>Görev değiştirince veya yeni ara sahneye geçince altyazılar Türkçe kalıyor mu?</b></summary>
Evet. Yükleyici, GTA VI'nın akış (streaming) belleğini takip eder ve aynı bellek yuvasına yeni bir görev/ara sahne metin bloğu yüklendiğinde (<code>REUSED_SLOT</code>) otomatik olarak algılayıp Türkçeleştirir.
</details>

<details>
<summary><b>Çeviride hata buldum, nasıl bildirebilirim?</b></summary>
GitHub <b>Issues</b> sekmesinden gördüğünüz hatalı satırı veya ekran görüntüsünü paylaşabilirsiniz; sonraki sürümde hemen düzeltilir.
</details>

---

## Geliştiriciler İçin Kaynak Koddan Derleme

Harici hiçbir Rust paketi (crate) gerektirmez — yalnızca Rust (`x86_64-pc-windows-msvc`):

```powershell
git clone https://github.com/vicdum/gta-6-turkce-yama.git
cd gta-6-turkce-yama
cargo build --release
```

Çıktı dosyası: `target\release\gta6_tr.dll` (statik CRT `.cargo/config.toml` ile otomatik etkindir).

`.tsv` / `.json` çeviri dosyalarından telif-temiz `gta6_tr.trbin` sürüm paketi üretmek için:

```powershell
python tools\pack_release.py --inputs yol\turkish_mod_pack.zip yol\settings_full_tr.json yol\pause_menu_tr.json
```

---

## English Summary

**GTA 6 Turkish Localization (`gta-6-turkce-yama`)** is an open-source, zero-dependency Rust runtime localization loader (`.dll` / `.asi`) for **Grand Theft Auto VI** on Windows x64 compatibility layers (**VODKA**, **LARP / CNF-Larp / LarpCity**, **VIctory**, **ViceHook**).

- **Non-destructive:** Never touches `.rpf` archives or game `.exe` binaries.
- **Universal & zero-dependency:** Statically linked MSVC CRT (`+crt-static`), works on any 64-bit Windows 10/11 PC.
- **Fast & copyright-clean:** Uses a compact 64-bit FNV-1a hash-indexed binary dictionary (`.trbin`) loaded into a single contiguous arena (`<100 ms`), containing no copyrighted English game text.

---

## Yasal Uyarı / Legal Disclaimer

Bu depo yalnızca açık kaynaklı bellek içi yerelleştirme yükleyicisini (Rust) ve çeviri paketleme aracını içerir. Rockstar Games veya Take-Two Interactive'e ait hiçbir oyun dosyası, çalıştırılabilir dosya, şifreleme anahtarı veya telifli İngilizce oyun metni barındırmaz ve dağıtmaz.

## Lisans

[MIT License](LICENSE)
