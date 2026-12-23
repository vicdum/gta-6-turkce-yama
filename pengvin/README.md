# GTA VI Türkçe Yama (PengVIn — Yerel Linux Modu)

Grand Theft Auto VI (GTA 6) için açık kaynaklı, ücretsiz ve sansürsüz **%100 Türkçe yama** (`v1.2.0` / yükleyici `v4.0.0`).

## Özellikler

- **575.000+ oyun girdisi (450.175+ benzersiz Türkçe satır — %100 kapsam):** Ana menü, ayarlar, HUD, BuckMe, telefon uygulamaları, ana hikaye ve açık dünya altyazıları.
- **Hibrit 0 ms `CText::Get` kancası + `PRD0` güvenlik ağı:** PengVIn ABI v1 (`host->hooks.stage_entry` / `install_detour`) üzerinden oyun metin çağrılarını 0 ms anlık Türkçeleştirir; doğrudan `PRD0` okuyan bloklar için de VRAM tutarlı bellek yamalamasını korur.
- **Yerel PengVIn ABI v1 (`.so`):** `libgta6_tr.so` doğrudan PengVIn'in yerel Linux mod API'si üzerinden çalışır (`glibc >= 2.34`, harici kütüphane gerektirmez).
- **Sıfır dosya müdahalesi:** Oyunun `.rpf` veya çalıştırılabilir dosyalarını değiştirmez.
- **Anlık aç/kapat:** Oyun içinde **Duraklat → Ayarlar → PengVIn → Mods** menüsünden yamayı anlık olarak etkinleştirebilir veya devre dışı bırakabilirsiniz.

## Kurulum

1. `gta6-turkce-yama` klasörünü PengVIn mod dizinine bırakın (`~/.config/PengVIn/config.toml` içindeki `[title] mods` yolu veya PengVIn Launcher → **Mods** sekmesi).
2. PengVIn Launcher'da **GTA VI Türkçe Yama** modunun aktif olduğundan emin olun ve oyunu başlatın.
3. İsteğe bağlı özel çeviri düzeltmeleri için aynı klasöre `custom_tr.json` ekleyebilirsiniz.

## Bağlantılar

- **GitHub:** https://github.com/vicdum/gta-6-turkce-yama
- **Web Sayfası:** https://vicdum.github.io/gta-6-turkce-yama/
- **Sponsor:** [Clou.TR](https://clou.tr)
- **Lisans:** MIT
