# Parsel — Rust sürümü

Windows 11 için sekmeli, cam görünümlü masaüstü düzenleyici. Python + PyQt6 sürümünün Rust ile yazılmış, yerel Win32 + Direct2D karşılığıdır.

|  | Python sürümü | Rust sürümü |
|---|---|---|
| Arayüz | PyQt6 | Saf Win32 + Direct2D + DirectWrite |
| Dağıtım | ~60 MB klasör (PyInstaller) | **tek `parsel.exe`, ~1 MB** |
| Ek bağımlılık | Python / Qt DLL'leri | yok (yalnızca Windows'un kendi DLL'leri) |
| Yapılandırma | `%APPDATA%\Parsel\config.json` | aynı dosya, aynı biçim |
| CLI | `parsel-cli` | `parsel-cli.exe` (aynı komutlar) |

## Hemen kullan

`dist\parsel.exe` dosyasını çalıştırın. Kurulum gerekmez. İlk açılışta masaüstünüz dört bölmeye dağıtılır ve ayarlar penceresi açılır.

## Özellikler

- **Bölmeler:** Akrilik ya da Sıvı Cam arka planlıdır, yuvarlak köşelidir. Başlıktan sürükleyerek taşınır, kenarlardan boyutlandırılır, kilitlenebilir.
- **Sekmeler:** Bir bölmeyi diğerinin başlığına bırakınca birleşirler. Sekmeyi dışarı sürükleyince ayrılır. Başlıkta yatay sürükleyerek sekmeler sıralanır. Sekme çubuğu üstte ya da solda olabilir.
- **Başlığa toplama:** Bölme üzerine gelince açılır ve alttaki bölmeleri iter. Ekranın üstüne yaslanınca çekmece gibi çalışır.
- **Çift tıkla gizle:** Masaüstünün boş yerine çift tıklayınca tüm bölmeler kaybolur. Masaüstü simgesine çift tıklamak bunu tetiklemez.
- **Öğeler:** Gerçek kabuk simgeleri ve resim küçük resimleri gösterilir. Çoklu seçim (Ctrl, alan seçme), sürükle-bırak (bölmeler arası, Gezgin'e ve Gezgin'den, sürükleme görüntüsüyle) ve yerinde yeniden adlandırma (F2) desteklenir. Delete Geri Dönüşüm Kutusu'na taşır. Ctrl + tekerlek simge boyutunu değiştirir.
- **Sıralama kuralları:** Tür, uzantı ya da ad koşuluna bakar. Yeni dosyalar otomatik olarak doğru bölmeye gider.
- **Görünüm:** Koyu/açık mod, bölme başına renk tonu, opaklık, başlık rengi ve boyutu, simge tonu ve Bukalemun efekti.
- **Yaslama:** Diğer bölmelere, ekran kenarlarına ve ekranın ortasına yaslanır, kılavuz çizgileri görünür. Alt tuşuyla serbest taşınır.
- **Yedek:** Anlık görüntüler, günlük otomatik yedek, JSON dışa/içe aktarma, iki ekran arasında bölmeleri değiştirme.
- **Genel:** Tepsi simgesi, Windows ile başlatma, TR/EN dil desteği, çoklu ekran ve ekran başına DPI.

## parsel-cli (yapay zekâ ajanları için)

```powershell
parsel-cli describe
parsel-cli snapshot.save name="AI öncesi"
parsel-cli fence.create name="Faturalar" x=1556 y=446 w=340 h=152
parsel-cli rules.add field=name value=fatura to=Faturalar
parsel-cli rules.apply
```

Parsel açıksa komutlar adlandırılmış kanal üzerinden anında uygulanır. Kapalıysa yapılandırma dosyası güncellenir. Ajanlar için talimat dosyası: `docs/SKILL.md`.

## Derleme

**Windows'ta:** [Rust](https://rustup.rs) kurun ve `build.bat` dosyasını çalıştırın. Bu adım `dist\parsel.exe` ve `dist\parsel-cli.exe` dosyalarını üretir. Inno Setup 6 kuruluysa `Output\Parsel-Setup.exe` de oluşur.

**Linux'tan çapraz derleme:**
```bash
rustup target add x86_64-pc-windows-gnu
sudo apt install gcc-mingw-w64-x86-64
cargo build --release --target x86_64-pc-windows-gnu
```

**Testler** (platformdan bağımsız çekirdek: yapılandırma, eşitleme, kurallar, CLI): `cargo test`

## Kaynak yapısı

```
src/
  config.rs      yapılandırma, anlık görüntü, yedek (serde)
  core.rs        ilk kurulum, masaüstü eşitleme, kurallar
  commands.rs    parsel-cli komutları
  desktop.rs     tür tespiti, görünen ad, kurallar, sıralama
  i18n*.rs       Türkçe / İngilizce
  win/           Win32 katmanı: kabuk, simgeler, Direct2D, kancalar, kanal, sürükle-bırak
  ui/            bölme penceresi, yönetici, menüler, ayarlar, yardımcı pencereler
  bin/parsel-cli.rs
resources/       simge, manifest (PerMonitorV2 DPI), kılavuz
```

## Sorun giderme

- **Masaüstü simgeleri görünmüyor:** *Ayarlar → Hakkında → Windows masaüstü simgelerini göster* düğmesine basın ya da `parsel.exe --restore-icons` çalıştırın.
- **Yavaşlık / donma:** Başlangıç adımlarının süreleri ve 400 ms'den uzun süren simge yüklemeleri `%APPDATA%\Parsel\parsel.log` dosyasına yazılır. Bu dosyayı paylaşarak sorunun kaynağı bulunabilir.
- **Program çöktü:** Masaüstü simgeleri otomatik olarak geri gelir. Ayrıntılar `%APPDATA%\Parsel\crash.log` dosyasına yazılır.
