# SoD2 Mod Manager

[English](../README.md) · [Türkçe](README.tr.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · [Русский](README.ru.md) · [Polski](README.pl.md) · [Українська](README.uk.md) · [Čeština](README.cs.md) · **Nederlands** · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md)

Een modmanager voor **State of Decay 2** op Windows en Linux. Installeer mods door ze te slepen, stel de laadvolgorde in, bekijk conflicten, wissel van profiel en download met één klik van Nexus Mods.

![Mijn mods, donker thema](screenshots/mods-dark.png)

## Functies

- **Installeren**: sleep `.zip`-, `.7z`-, `.rar`- of `.pak`-bestanden naar het venster. Zowel pak-mods als losse *cooked*-mods (`.uasset`) werken; cooked-bestanden worden automatisch op de echte paden van het spel geplaatst.
- **Laadvolgorde** door rijen te slepen. Als twee mods hetzelfde bestand wijzigen, wint de mod die lager in de lijst staat.
- **Conflicten**: zie welke mod welk bestand overschrijft, ook bij paks die je met de hand in het spel hebt gezet.
- **Profielen**: bewaar meerdere modsets en wissel ertussen.
- **Nexus Mods**: afbeeldingen, beschrijvingen, categorieën, updatemeldingen en het tabblad Ontdekken werken zonder account. Koppel je account om met één klik te downloaden en bij te werken.
- **Veilig ontworpen**: mods blijven in de bibliotheek van de manager en worden met hardlinks aan het spel gekoppeld. Bestanden die de manager niet heeft geplaatst, worden nooit verwijderd; alles wat overschreven moet worden, krijgt eerst een back-up.
- **16 talen**, automatisch gekozen op basis van je systeem, met een licht, donker of systeemthema.
- **Lettertypepatch voor meer talen**: de lettertypen van het spel missen de Turkse letters ğ ş ı İ en de meeste andere letters met accenten. *Instellingen → Taalondersteuning* voegt heel Latijn Uitgebreid-A (Turks, Pools, Tsjechisch, Roemeens, Hongaars, Kroatisch en meer) toe aan de eigen lettertypen van het spel, in de stijl van elk lettertype, en installeert het als mod die je kunt uitschakelen. De patch wordt gemaakt uit je eigen spelbestanden, dus er worden geen lettertypebestanden verspreid.

![Ontdekken, licht thema](screenshots/discover-light.png)

## Downloaden

Haal de nieuwste versie op via [Releases](https://github.com/yusuf-toktas/StateOfDecay2ModManager/releases/latest).

| Systeem | Bestand |
|---|---|
| Windows 10/11 (64-bit) | `SoD2ModManager-<versie>-Setup.exe` |
| Debian, Ubuntu, Linux Mint | `SoD2-Mod-Manager_<versie>_amd64.deb` |
| Fedora, openSUSE | `SoD2-Mod-Manager-<versie>-1.x86_64.rpm` |
| Elke Linux-distributie | `SoD2-Mod-Manager_<versie>_amd64.AppImage` |

- Het Windows-installatieprogramma heeft geen beheerdersrechten nodig en installeert Microsoft Edge WebView2 als dat ontbreekt. De bestanden zijn nog niet ondertekend, dus SmartScreen kan bij de eerste start waarschuwen: kies *Meer informatie* → *Toch uitvoeren*.
- Op Linux installeren de `.deb`- en `.rpm`-pakketten WebKitGTK 4.1 als afhankelijkheid; de AppImage heeft een eigen kopie.

## Gebruik

1. Start het spel één keer zodat de map `Saved` bestaat en open daarna SoD2 Mod Manager. De spelmap en de map `Saved` worden automatisch gevonden en zijn te wijzigen in *Instellingen*.
2. Sleep modarchieven naar het venster of klik op **Mod toevoegen**. Bestanden die van Nexus Mods zijn gedownload, worden automatisch aan hun modpagina gekoppeld.
3. Sleep rijen om de volgorde in te stellen en zet mods aan of uit met de schakelaars. Breng wijzigingen aan terwijl het spel gesloten is.
4. Voor downloaden met één klik open je *Instellingen → Nexus Mods-account*, plak je je [persoonlijke API-sleutel](https://www.nexusmods.com/users/myaccount?tab=api) en zet je de optie `nxm://` aan.
   - **Premium-accounts**: de knoppen *Downloaden* en *Bijwerken* installeren mods direct.
   - **Gratis accounts**: de Nexus-pagina van de mod opent; klik daar op **Mod Manager Download** en de mod wordt automatisch geïnstalleerd. Nexus Mods staat geen directe downloads toe voor gratis accounts.

| | Windows | Linux (Steam met Proton) |
|---|---|---|
| Waar mods worden geplaatst | `%LOCALAPPDATA%\StateOfDecay2\Saved`<br>Microsoft Store: `%LOCALAPPDATA%\Packages\Microsoft.Dayton_8wekyb3d8bbwe\LocalCache\Local\StateOfDecay2\Saved` | `…/steamapps/compatdata/495420/pfx/drive_c/users/steamuser/AppData/Local/StateOfDecay2/Saved` |
| Bibliotheek en instellingen | `%LOCALAPPDATA%\SoD2ModManager` | `~/.local/share/sod2-mod-manager` |
| Nexus-API-sleutel | Windows Referentiebeheer | een bestand dat alleen jouw gebruiker kan lezen |

Pak-mods worden geplaatst als `Saved/Paks/NNN-naam_P.pak` (NNN is de positie in de lijst) en cooked-mods in `Saved/Cooked/WindowsNoEditor/`.

## Beperkingen

- Mods die een *integration pak* nodig hebben (bijvoorbeeld WWCC), hebben nog steeds de [State of Decay 2 Mod Manager van Heilos](https://www.nexusmods.com/stateofdecay2/mods/96) nodig om die te maken.
- De regel voor de laadvolgorde volgt de pak-prioriteit van Unreal Engine 4; aangenomen wordt dat losse cooked-bestanden winnen van paks.
- De lettertypepatch voegt alleen letters toe voor talen met het Latijnse schrift; hij vertaalt het spel niet. Maak hem opnieuw na een game-update.

## Bouwen vanuit de broncode

De app is geschreven in Rust met [Tauri 2](https://tauri.app). Je hebt de stabiele Rust-toolchain nodig.

- Windows: `./build-windows.ps1` bouwt de app en, met Inno Setup 6 geïnstalleerd, het installatieprogramma in `dist/`.
- Linux-pakketten op Windows: start Docker Desktop en voer `./build-linux.ps1` uit.
- Linux-pakketten op Linux: `installer/linux/build.sh` (vereist `cargo install tauri-cli --version "^2"` en de WebKitGTK 4.1-ontwikkelpakketten uit `installer/linux/Dockerfile`).
- Tests: `cargo test`.

## Vertalingen

De teksten van de interface staan in `ui/locales/<taal>.json`. Om een taal toe te voegen of te verbeteren, kopieer je `en.json`, vertaal je de waarden en behoud je elke `{plaatshouder}`; `cargo test` controleert of alle bestanden dezelfde sleutels hebben. Nieuwe talen voeg je toe aan `LANGS` bovenaan `ui/app.js`.

## Licentie

[Apache-licentie 2.0](../LICENSE). Dit project is niet verbonden aan of goedgekeurd door Undead Labs, Microsoft of Nexus Mods.
