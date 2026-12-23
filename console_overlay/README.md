# GTA VI Türkçe Yama — Konsol Ekran Yakalama Canlı Çeviri Overlay (PS5 / Xbox Series X|S)

PS5 ve Xbox Series X|S konsollarında oyun dosyalarına veya konsol yazılımına dokunmadan **canlı Türkçe altyazı ve menü çevirisi** yapmanızı sağlayan sıfır bağımlılıklı, çevrimdışı yardımcı araç.

## Nasıl Çalışır?

1. Konsol görüntünüzü PC'ye aktarın:
   - **PS5:** Sony **PS Remote Play** uygulaması (veya Chiaki-ng / HDMI Capture Card / OBS)
   - **Xbox Series X|S:** Windows **Xbox Uygulaması → Uzaktan Oynatma (Remote Play)** (veya HDMI Capture Card / OBS)
2. **`Baslat.bat`** dosyasına çift tıklayın (Windows 10/11 + Python 3 yeterlidir; **ek `pip` paketi veya API anahtarı gerekmez**).
3. **Bölge Seç (Altyazı Alanı)** butonuna tıklayıp oyun ekranındaki altyazı (veya menü) alanını fareyle çizin.
4. Windows'un yerleşik çevrimdışı OCR motoru (`Windows.Media.Ocr`) değişen her altyazıyı ~30–50 ms içinde okur, **450.157+ benzersiz satırlık `gta6_tr.trbin`** (veya `gta6_tr.dll`) sözlüğünde 64-bit FNV-1a hash ile **0 ms'de** eşleştirir ve Türkçe altyazıyı konsol penceresinin üzerine tıklama geçirgen (click-through) yarı saydam katman olarak yansıtır.

## Öne Çıkan Özellikler

- **%100 Çevrimdışı ve Ücretsiz:** Harici API, abonelik, bulut ücreti veya `pip install` gerekmez.
- **Sıfır Konsol Müdahalesi:** PS5 / Xbox dosyalarını değiştirmez, ban veya garanti riski oluşturmaz.
- **Tıklama Geçirgen (Click-Through) Katman:** Altyazı kutusu kilitliyken fare ve kontrolcü girişleri doğrudan Remote Play / OBS penceresine geçer.
- **Akıllı Kare Farkı (Frame-Diff):** Ekranda altyazı değişmediği sürece OCR tetiklenmez; işlemci kullanımı neredeyse %0'dır.
- **İsteğe Bağlı Çevrimiçi Yedek:** Yayın sıkıştırması nedeniyle OCR'ın tek harf yanlış okuduğu nadir satırlar için arayüzden isteğe bağlı yedek çeviri açılabilir (varsayılan kapalı).
- **Özel Sözlük Desteği:** Klasöre `custom_tr.json` koyarak kendi düzeltmelerinizi ekleyebilirsiniz.

## Gereksinimler

- Windows 10 veya Windows 11 (yerleşik İngilizce `en-US` OCR dil paketi — çoğu sistemde hazır gelir; yoksa *Ayarlar → Saat ve Dil → Dil ve Bölge → İngilizce (ABD)* ekleyin)
- Python 3.9+ (`tkinter` standart kurulumla gelir)
- Yanında `gta6_tr.trbin` veya `gta6_tr.dll` dosyası (hazır Release paketinde `gta6_tr.trbin` dahildir)

## Komut Satırı Testi

Bir ekran görüntüsü üzerinde OCR + sözlük eşleşmesini hızlıca test etmek için:

```powershell
python gta6_console_tr.py --test-image ornek_altyazi.png
```
