# Değişiklik günlüğü

## 1.1.0
**Yeni**
- **Klasör portalı:** Bir bölme ya da sekme, herhangi bir klasörün içeriğini canlı gösterir. Alt klasörlere çift tıklayarak girilir; geri çıkmak için başlıktaki ‹ düğmesi ya da Backspace kullanılır. Portala bırakılan dosyalar o klasöre taşınır, işlem geri alınabilir. Portalın sıralaması ayrıca seçilebilir.
- **Bölme içinde arama:** Bölmeye tıklayıp yazmaya başlayınca öğeler süzülür. Enter ilk eşleşmeyi açar, Esc aramayı kapatır, Ctrl+F arama kutusunu açar.
- **Ekran düzenine göre otomatik yerleşim:** Her monitör düzeni için bölme yerleşimi ayrı hatırlanır; monitör takılıp çıkarılınca o düzenin yerleşimi geri gelir. Program kapalıyken düzen değiştiyse açılışta uygulanır. Hiç görülmemiş bir düzende ekran dışında kalan bölmeler görünür alana çekilir.
- `parsel-cli fence.create … folder=<yol>` ve `tab.add … folder=<yol>` ile portal oluşturma. `list` çıktısı portal içeriğini de gösterir.

**Değişen**
- Kurallar ve "Şuraya taşı" menüsü klasör portallarını hedef olarak kullanmaz; portal dosya sistemiyle çalışır.

## 1.0.1
- Fare kancası ayrı iş parçacığına taşındı: Parsel meşgulken sistem faresinin donması giderildi.
- Simgeler arka planda yükleniyor; OneDrive'da yalnızca bulutta duran dosyalar indirilmiyor.
- Gezgin'e giden komutlara ve tek kopya kontrolüne zaman aşımı eklendi.
- Başlangıç süreleri ve yavaş simge yüklemeleri `%APPDATA%\Parsel\parsel.log` dosyasına yazılıyor.

## 1.0.0
- İlk Rust sürümü.
