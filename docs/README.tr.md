# SoD2 Mod Yöneticisi

[English](../README.md) · **Türkçe** · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · [Русский](README.ru.md) · [Polski](README.pl.md) · [Українська](README.uk.md) · [Čeština](README.cs.md) · [Nederlands](README.nl.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md)

Windows ve Linux için bir **State of Decay 2** mod yöneticisi. Modları sürükleyip bırakarak kurun, yük sırasını ayarlayın, çakışmaları görün, profiller arasında geçin ve Nexus Mods'tan tek tıkla indirin.

![Modlarım, koyu tema](screenshots/mods-dark.png)

## Özellikler

- `.zip`, `.7z`, `.rar` veya `.pak` dosyalarını pencereye bırakarak **kurun**. Pak modları ve gevşek *cooked* modlar (`.uasset`) desteklenir; cooked dosyalar oyundaki gerçek yollarına otomatik yerleştirilir.
- Satırları sürükleyerek **yük sırasını** ayarlayın. İki mod aynı dosyayı değiştirirse listede altta olan kazanır.
- **Çakışmalar**: hangi modun hangi dosyayı ezdiğini görün; oyuna elle kopyaladığınız paklar da dahil.
- **Profiller**: birden çok mod seti tutun ve aralarında geçiş yapın.
- **Nexus Mods**: görseller, açıklamalar, kategoriler, güncelleme rozetleri ve Keşfet sekmesi hesap olmadan çalışır. Tek tıkla indirme ve güncelleme için hesabınızı bağlayın.
- **Güvenli tasarım**: modlar yöneticinin kütüphanesinde kalır ve oyuna hardlink olarak bağlanır. Yöneticinin koymadığı dosyalar asla silinmez; üzerine yazılması gereken her dosya önce yedeklenir.
- Sisteminize göre otomatik seçilen **16 dil**; açık, koyu veya sistem teması.
- **Daha fazla dil için font yaması**: Oyunun fontlarında Türkçe ğ ş ı İ ve diğer aksanlı harflerin çoğu yok. *Ayarlar → Dil desteği*, Latin Genişletilmiş-A'nın tamamını (Türkçe, Lehçe, Çekçe, Rumence, Macarca, Hırvatça ve diğerleri) oyunun kendi fontlarına, her fontun kendi stilinde ekler ve kapatabileceğiniz bir mod olarak kurar. Yama sizin oyun dosyalarınızdan oluşturulur; hiçbir font dosyası dağıtılmaz.

![Keşfet, açık tema](screenshots/discover-light.png)

## İndirme

En son sürümü [Releases](https://github.com/yusuf-toktas/StateOfDecay2ModManager/releases/latest) sayfasından alın.

| Sistem | Dosya |
|---|---|
| Windows 10/11 (64 bit) | `SoD2ModManager-<sürüm>-Setup.exe` |
| Debian, Ubuntu, Linux Mint | `SoD2-Mod-Manager_<sürüm>_amd64.deb` |
| Fedora, openSUSE | `SoD2-Mod-Manager-<sürüm>-1.x86_64.rpm` |
| Tüm Linux dağıtımları | `SoD2-Mod-Manager_<sürüm>_amd64.AppImage` |

- Windows kurulumu yönetici izni istemez ve eksikse Microsoft Edge WebView2'yi kurar. Dosyalar henüz kod imzalı değildir; bu yüzden SmartScreen ilk açılışta uyarabilir: *Ek bilgi* → *Yine de çalıştır* seçin.
- Linux'ta `.deb` ve `.rpm` paketleri WebKitGTK 4.1'i bağımlılık olarak kurar; AppImage kendi kopyasını taşır.

## Kullanım

1. `Saved` klasörünün oluşması için oyunu bir kez başlatın, sonra SoD2 Mod Yöneticisi'ni açın. Oyun ve `Saved` klasörleri otomatik bulunur, *Ayarlar*'dan değiştirilebilir.
2. Mod arşivlerini pencereye bırakın ya da **Mod ekle**'ye basın. Nexus Mods'tan indirilen dosyalar mod sayfalarına otomatik bağlanır.
3. Sırayı ayarlamak için satırları sürükleyin, modları anahtarlarla açıp kapatın. Değişiklikleri oyun kapalıyken yapın.
4. Tek tıkla indirme için *Ayarlar → Nexus Mods hesabı* bölümünü açın, [kişisel API anahtarınızı](https://www.nexusmods.com/users/myaccount?tab=api) yapıştırın ve `nxm://` seçeneğini açın.
   - **Premium hesaplar**: *İndir* ve *Güncelle* düğmeleri modları doğrudan kurar.
   - **Ücretsiz hesaplar**: modun Nexus sayfası açılır; orada **Mod Manager Download**'a basın, mod otomatik kurulur. Nexus Mods ücretsiz hesaplara doğrudan indirme izni vermez.

| | Windows | Linux (Proton ile Steam) |
|---|---|---|
| Modların kurulduğu yer | `%LOCALAPPDATA%\StateOfDecay2\Saved`<br>Microsoft Store: `%LOCALAPPDATA%\Packages\Microsoft.Dayton_8wekyb3d8bbwe\LocalCache\Local\StateOfDecay2\Saved` | `…/steamapps/compatdata/495420/pfx/drive_c/users/steamuser/AppData/Local/StateOfDecay2/Saved` |
| Kütüphane ve ayarlar | `%LOCALAPPDATA%\SoD2ModManager` | `~/.local/share/sod2-mod-manager` |
| Nexus API anahtarı | Windows Kimlik Bilgileri Yöneticisi | yalnızca sizin kullanıcınızın okuyabildiği bir dosya |

Pak modları `Saved/Paks/NNN-ad_P.pak` (NNN listedeki sıra) olarak, cooked modlar `Saved/Cooked/WindowsNoEditor/` altına yerleştirilir.

## Sınırlamalar

- *Entegrasyon pak'ı* isteyen modlar (ör. WWCC) için bu pak'ı oluşturmak üzere hâlâ [Heilos'un State of Decay 2 Mod Manager'ı](https://www.nexusmods.com/stateofdecay2/mods/96) gerekir.
- Yük sırası kuralı Unreal Engine 4'ün pak önceliğini izler; gevşek cooked dosyaların pak'ları ezdiği varsayılır.
- Font yaması yalnızca Latin alfabeli diller için harf ekler; oyunu çevirmez. Oyun güncellendikten sonra yeniden oluşturun.

## Kaynaktan derleme

Uygulama Rust ve [Tauri 2](https://tauri.app) ile yazılmıştır. Kararlı (stable) Rust araç zinciri gerekir.

- Windows: `./build-windows.ps1` uygulamayı ve Inno Setup 6 kuruluysa kurulum dosyasını `dist/` içine derler.
- Windows'ta Linux paketleri: Docker Desktop'ı başlatıp `./build-linux.ps1` çalıştırın.
- Linux'ta Linux paketleri: `installer/linux/build.sh` (`cargo install tauri-cli --version "^2"` ve `installer/linux/Dockerfile` içinde listelenen WebKitGTK 4.1 geliştirme paketleri gerekir).
- Testler: `cargo test`.

## Çeviriler

Arayüz metinleri `ui/locales/<dil>.json` dosyalarındadır. Bir dil eklemek veya düzeltmek için `en.json`'u kopyalayın, değerleri çevirin ve tüm `{yer_tutucuları}` koruyun; `cargo test` tüm dosyaların aynı anahtarlara sahip olduğunu denetler. Yeni diller `ui/app.js` başındaki `LANGS` listesine eklenir.

## Lisans

[Apache Lisansı 2.0](../LICENSE). Bu proje Undead Labs, Microsoft veya Nexus Mods ile bağlantılı değildir ve onlar tarafından onaylanmamıştır.
