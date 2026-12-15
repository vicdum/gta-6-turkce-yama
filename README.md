# GTA 6 Türkçe Yama — Grand Theft Auto VI Türkçe Altyazı & Menü Yaması

[![Durum](https://img.shields.io/badge/Durum-Aktif%20Geliştirme-brightgreen?style=flat-square)](#çeviri-ilerleme-durumu)
[![Sürüm](https://img.shields.io/badge/Yükleyici-v3.0%20(Rust)-orange?style=flat-square)](https://github.com)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-blue?style=flat-square)](#kurulum)
[![Uyumluluk](https://img.shields.io/badge/Uyumluluk-VODKA%20%E2%80%A2%20LARP%20%E2%80%A2%20VIctory%20%E2%80%A2%20ViceHook-6f42c1?style=flat-square)](#uyumlu-başlatıcılar-ve-portlar)
[![Türkçe Karakter](https://img.shields.io/badge/Türkçe%20Font-ç%20ğ%20ı%20İ%20ö%20ş%20ü%20%E2%9C%93-success?style=flat-square)](#özellikler)
[![Lisans](https://img.shields.io/badge/Lisans-MIT-lightgrey?style=flat-square)](LICENSE)

**Grand Theft Auto VI (GTA 6 / GTA VI)** için **ücretsiz**, **açık kaynaklı**, **sansürsüz** ve **orijinal `.rpf` oyun dosyalarına hiç dokunmadan** çalışan en kapsamlı **Türkçe Yama (Menü, Arayüz ve Altyazı)** projesi.

> **Hızlı İndirme:** Hazır kurulum paketi (`GTA6-Turkce-Yama.zip`) için sağdaki **[Releases](../../releases)** sayfasına gidin. Sadece 2 dosyayı `mods` klasörüne kopyalamanız yeterli!

---

## Çeviri İlerleme Durumu

| Aşama | Kapsam | Satır Sayısı | Durum |
| :--- | :--- | :---: | :---: |
| **Menü & Ayarlar** | Ana Menü, Duraklatma (Pause) Menüsü, Tüm Ayarlar & Açıklamalar, Kayıt/Yükleme Diyalogları | ~1.000 | ✅ **%100 Tamamlandı** |
| **Aşama 1 — Arayüz & Sistem (`stage1_ui`)** | Tüm HUD, Görev Hedefleri, İpuçları, Silah/Araç/Eşya Açıklamaları, Telefon Uygulamaları | ~29.836 | ✅ **%100 Tamamlandı** |
| **Aşama 2 — Ana Hikaye (`stage2_story`)** | Hikaye Modu Görev Diyalogları ve Ara Sahne Altyazıları (Jason & Lucia) | ~201.907 | 🔄 **Çevriliyor (Çok Yakında)** |
| **Aşama 3 — Açık Dünya (`stage3_world`)** | NPC Diyalogları, VCPD Polis Telsizi, Sosyal Medya (WAiNK) Yorumları & Mini Oyunlar | ~228.099 | ⏳ **Sırada** |

---

## Neden Bu GTA 6 Türkçe Yama?

- **Orijinal Oyun Dosyalarını (`.rpf`) Bozmaz:** `data.rpf` veya `story000.rpf` arşivlerini düzenlemez, yeniden paketlemez. Çalışma zamanında (runtime) bellek içi çeviri yapar. Yamayı kapattığınız anda oyun %100 orijinal haline döner.
- **Gerçek GTA Dili — %100 Sansürsüz & Doğal Türkçe:** Yapay *"lanet olası / kahretsin"* TV dublajı klişeleri yerine; Rockstar Games'in kara mizahı, Leonida / Vice City sokak argosu, sansürsüz diyalogları, deyim uyarlamaları, Jason & Lucia samimiyeti ve gerçekçi polis telsizi dili korunur.
- **Tam Türkçe Karakter Desteği (`ç, ğ, ı, İ, ö, ş, ü`):** Oyunun yerel fontlarıyla kutucuk (`□`) veya kayma olmadan kusursuz görüntülenir.
- **Sıfır FPS Düşüşü & Anlık Açılış (`<100 ms`):** Çeviriler 64-bit FNV-1a hash indeksli kompakt ikili sözlük (`gta6_tr.trbin`) olarak tek bitişik bellek arenasına yüklenir. Oyun performansını etkilemez.
- **Tüm Windows x64 PC'lerde Çalışır:** Statik MSVC CRT (`+crt-static`) ile derlenmiştir; eksik `vcruntime140.dll` veya VC++ paketi hatası vermez.
- **%100 Açık Kaynak & Şeffaf Güvenlik:** Yükleyici (`src/lib.rs`) sıfır harici bağımlılıkla saf Rust dilinde yazılmıştır. Şüphe duyan herkes kodu inceleyip [GitHub Actions](.github/workflows/build.yml) veya tek bir `cargo build --release` komutuyla kendi `.dll` dosyasını derleyebilir.

---

## Uyumlu Başlatıcılar ve Portlar

`gta6_tr.dll`, belirli bir başlatıcıya bağımlı değildir; `.dll` veya `.asi` yükleyebilen tüm GTA VI PC uyumluluk katmanlarında sorunsuz çalışır:

| Başlatıcı / Katman | Mod Klasörü Yolu | Destek |
| :--- | :--- | :---: |
| **VODKA (`skuza-oss/vodka`)** | `%LOCALAPPDATA%\larp\mods` *(veya VODKA → Mods → Open folder)* | ✅ Tam Destek |
| **LARP / LarpCity** | `%LOCALAPPDATA%\larp\mods` | ✅ Tam Destek |
| **VIctory** | `%LOCALAPPDATA%\victory\mods` | ✅ Tam Destek |
| **ViceHook / ASI Yükleyiciler** | İlgili `mods` klasörü *(gerekirse uzantıyı `gta6_tr.asi` yapın)* | ✅ Tam Destek |

---

## Kurulum (GTA 6 Türkçe Yama Nasıl Kurulur?)

1. **[Releases](../../releases)** sayfasından en güncel **`GTA6-Turkce-Yama.zip`** dosyasını indirin.
2. Oyun açıksa tamamen kapatın.
3. Başlatıcınızın `mods` klasörünü açın:
   - **VODKA / LARP kullanıyorsanız:** Windows Çalıştır'a (`Win + R`) `%LOCALAPPDATA%\larp\mods` yazıp Enter'a basın (veya VODKA'da **Mods → Open folder** tıklayın).
   - **VIctory kullanıyorsanız:** `%LOCALAPPDATA%\victory\mods` klasörünü açın.
4. ZIP içindeki şu **2 dosyayı** doğrudan `mods` klasörüne kopyalayın:
   - `gta6_tr.dll`
   - `gta6_tr.trbin`
5. Başlatıcıya dönüp **Mods** listesini yenileyin, **`gta6_tr.dll`** modunu etkinleştirin ve oyunu başlatın.

> **Doğrulama:** Oyun açıldığında `mods` klasöründe otomatik olarak `gta6_tr.log` dosyası oluşur. Kaç satırın yüklendiğini ve hangi metin bloklarının Türkçeleştirildiğini buradan görebilirsiniz.

### Kişisel Çeviri Düzeltmesi (`custom_tr.json`)
Beğenmediğiniz bir satırı veya kendi teriminizi anında değiştirmek için `mods` klasörüne `custom_tr.json` adında basit bir dosya bırakabilirsiniz (en yüksek önceliğe sahiptir):
```json
{
  "Settings": "Ayarlar",
  "Wasted": "Öldün"
}
```

---

## Sıkça Sorulan Sorular (SSS)

<details>
<summary><b>GTA 6 Türkçe Yama ücretsiz ve güvenli mi?</b></summary>
Evet, tamamen ücretsiz ve MIT lisanslı açık kaynak bir projedir. <code>gta6_tr.dll</code> dosyasının tüm kaynak kodu bu repoda (<code>src/lib.rs</code>) açıktır; dilerseniz doğrudan kaynak koddan kendiniz derleyebilirsiniz.
</details>

<details>
<summary><b>Türkçe karakterlerde (ç, ğ, ı, İ, ö, ş, ü) kutucuk veya bozulma oluyor mu?</b></summary>
Hayır. GTA VI'nın yerel fontları tüm Türkçe karakterleri eksiksiz desteklemektedir; ek font yaması gerekmez.
</details>

<details>
<summary><b>Orijinal oyun dosyalarım bozulur mu? Yamayı nasıl kaldırırım?</b></summary>
Orijinal <code>.rpf</code> dosyalarına hiç dokunulmaz. Yamayı kaldırmak için başlatıcıdan <code>gta6_tr.dll</code> tikini kapatmanız veya <code>mods</code> klasöründen <code>gta6_tr.dll</code> ile <code>gta6_tr.trbin</code> dosyalarını silmeniz yeterlidir.
</details>

<details>
<summary><b>FPS düşüşü veya takılma yapar mı?</b></summary>
Hayır. Çeviri paketi oyun açılışında tek seferde (~25–80 ms) belleğe yüklenir ve oyun içi metin işaretçileri arka planda çok hafif bir taramayla güncellenir; GPU veya oyun döngüsüne ek yük bindirmez.
</details>

<details>
<summary><b>Çeviride hata buldum, nasıl bildirebilirim?</b></summary>
GitHub <b>Issues</b> sekmesinden gördüğünüz hatalı satırın ekran görüntüsünü veya metnini paylaşabilirsiniz; sonraki sürümde düzeltilir.
</details>

---

## Kaynak Koddan Derleme (Geliştiriciler)

Harici hiçbir Rust paketi (crate) gerekmez — yalnızca Rust (`x86_64-pc-windows-msvc`):

```powershell
cargo build --release
```

Derlenen dosya: `target\release\gta6_tr.dll` (statik CRT otomatik etkindir).

Kendi `.tsv` / `.json` çeviri dosyalarınızdan telif-temiz `gta6_tr.trbin` sürüm paketi üretmek için:

```powershell
python tools\pack_release.py --inputs yol\turkish_mod_pack.zip yol\settings_full_tr.json yol\pause_menu_tr.json
```

---

## English Summary

**GTA 6 Turkish Localization (`gta6_tr`)** is an open-source, zero-dependency Rust runtime localization loader (`.dll` / `.asi`) for **Grand Theft Auto VI** on Windows x64 compatibility layers (**VODKA**, **LARP / LarpCity**, **VIctory**, **ViceHook**).

- **Non-destructive:** Does not modify or repack `.rpf` archives.
- **Fast & clean:** Uses a compact 64-bit FNV-1a hash-indexed binary dictionary (`.trbin`) loaded into a single contiguous memory arena (`<100 ms`).
- **Build from source:** `cargo build --release` (statically linked MSVC CRT, zero external crates).

---

## Yasal Uyarı / Legal Disclaimer

Bu depo yalnızca açık kaynaklı bellek içi yerelleştirme yükleyicisini (Rust) ve çeviri paketleme aracını içerir. Rockstar Games veya Take-Two Interactive'e ait hiçbir oyun dosyası, çalıştırılabilir dosya, şifreleme anahtarı veya telifli İngilizce oyun metni barındırmaz ve dağıtmaz.

## Lisans

[MIT License](LICENSE)
