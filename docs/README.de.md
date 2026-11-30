# SoD2 Mod Manager

[English](../README.md) · [Türkçe](README.tr.md) · **Deutsch** · [Français](README.fr.md) · [Español](README.es.md) · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · [Русский](README.ru.md) · [Polski](README.pl.md) · [Українська](README.uk.md) · [Čeština](README.cs.md) · [Nederlands](README.nl.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md)

Ein Mod-Manager für **State of Decay 2** unter Windows und Linux. Mods per Drag & Drop installieren, die Ladereihenfolge festlegen, Konflikte sehen, Profile wechseln und mit einem Klick von Nexus Mods herunterladen.

![Meine Mods, dunkles Design](screenshots/mods-dark.png)

## Funktionen

- **Installieren**: `.zip`-, `.7z`-, `.rar`- oder `.pak`-Dateien einfach ins Fenster ziehen. Pak-Mods und lose *Cooked*-Mods (`.uasset`) funktionieren beide; Cooked-Dateien landen automatisch an den echten Pfaden des Spiels.
- **Ladereihenfolge** durch Ziehen der Zeilen. Ändern zwei Mods dieselbe Datei, gewinnt die weiter unten stehende.
- **Konflikte**: sehen, welche Mod welche Datei überschreibt, auch bei Paks, die von Hand ins Spiel kopiert wurden.
- **Profile**: mehrere Mod-Sets anlegen und zwischen ihnen wechseln.
- **Nexus Mods**: Bilder, Beschreibungen, Kategorien, Update-Hinweise und der Tab „Entdecken“ funktionieren ohne Konto. Für Downloads und Updates per Klick *meldest du dich mit Nexus Mods an* (im Browser; die App sieht dein Passwort nie).
- **Sicher**: Mods bleiben in der Bibliothek des Managers und werden per Hardlink ins Spiel eingebunden. Dateien, die der Manager nicht abgelegt hat, werden nie gelöscht; alles, was überschrieben werden muss, wird vorher gesichert.
- **16 Sprachen**, automatisch passend zum System gewählt, mit hellem, dunklem oder System-Design.
- **Schrift-Patch für weitere Sprachen**: Den Schriften des Spiels fehlen die türkischen Buchstaben ğ ş ı İ und die meisten anderen Buchstaben mit Akzenten. *Einstellungen → Sprachunterstützung* ergänzt die spieleigenen Schriften um das ganze Lateinisch Erweitert-A (Türkisch, Polnisch, Tschechisch, Rumänisch, Ungarisch, Kroatisch und mehr), jeweils im Stil der Schrift, und installiert es als Mod, den du abschalten kannst. Der Patch entsteht aus deinen eigenen Spieldateien, es werden also keine Schriftdateien weitergegeben.

![Entdecken, helles Design](screenshots/discover-light.png)

## Download

Die neueste Version gibt es unter [Releases](https://github.com/yusuf-toktas/StateOfDecay2ModManager/releases/latest).

| System | Datei |
|---|---|
| Windows 10/11 (64 Bit) | `SoD2ModManager-<Version>-Setup.exe` |
| Windows 10/11, ohne Installation | `SoD2ModManager-<Version>-portable-x64.zip` |
| Debian, Ubuntu, Linux Mint | `SoD2-Mod-Manager_<Version>_amd64.deb` |
| Fedora, openSUSE | `SoD2-Mod-Manager-<Version>-1.x86_64.rpm` |
| Jede Linux-Distribution | `SoD2-Mod-Manager_<Version>_amd64.AppImage` |

- Der Windows-Installer braucht keine Administratorrechte und installiert Microsoft Edge WebView2, falls es fehlt (das portable Zip braucht es bereits installiert, wie auf jedem Windows 11). Die Dateien sind noch nicht signiert ([Code-Signing-Richtlinie](../CODE_SIGNING_POLICY.md)), daher kann SmartScreen beim ersten Start warnen: *Weitere Informationen* → *Trotzdem ausführen*.
- Unter Linux ziehen die `.deb`- und `.rpm`-Pakete WebKitGTK 4.1 als Abhängigkeit nach; das AppImage bringt es selbst mit.
- Jede Version wird von GitHub Actions gebaut und kommt mit `SHA256SUMS.txt`, einer SBOM und signierten Build-Attestierungen: `sha256sum -c SHA256SUMS.txt --ignore-missing` oder `gh attestation verify <Datei> --repo yusuf-toktas/StateOfDecay2ModManager`.

## Verwendung

1. Starte das Spiel einmal, damit sein `Saved`-Ordner existiert, und öffne dann SoD2 Mod Manager. Spiel- und `Saved`-Ordner werden automatisch erkannt und lassen sich in den *Einstellungen* ändern.
2. Ziehe Mod-Archive ins Fenster oder klicke auf **Mod hinzufügen**. Von Nexus Mods geladene Dateien werden automatisch mit ihrer Mod-Seite verknüpft.
3. Ziehe Zeilen, um die Reihenfolge festzulegen, und schalte Mods mit den Schaltern an oder aus. Änderungen bei geschlossenem Spiel vornehmen.
4. Für Downloads per Klick öffne *Einstellungen → Nexus-Mods-Konto*, drücke **Mit Nexus Mods anmelden**, erlaube den Zugriff auf der Nexus-Mods-Seite, die sich im Browser öffnet, und aktiviere die `nxm://`-Option. (Die Anmeldung wird freigeschaltet, sobald Nexus Mods die App registriert hat; bis dahin lade Mods auf der Website herunter und zieh sie in die App.)
   - **Premium-Konten**: Die Schaltflächen *Herunterladen* und *Updaten* installieren Mods direkt.
   - **Kostenlose Konten**: Die Nexus-Seite der Mod öffnet sich; dort **Mod Manager Download** drücken, und die Mod wird automatisch installiert. Nexus Mods erlaubt kostenlosen Konten keine direkten Downloads.

| | Windows | Linux (Steam mit Proton) |
|---|---|---|
| Hier werden Mods abgelegt | `%LOCALAPPDATA%\StateOfDecay2\Saved`<br>Microsoft Store: `%LOCALAPPDATA%\Packages\Microsoft.Dayton_8wekyb3d8bbwe\LocalCache\Local\StateOfDecay2\Saved` | `…/steamapps/compatdata/495420/pfx/drive_c/users/steamuser/AppData/Local/StateOfDecay2/Saved` |
| Bibliothek und Einstellungen | `%LOCALAPPDATA%\SoD2ModManager` | `~/.local/share/sod2-mod-manager` |
| Nexus-Mods-Anmeldung (nur das Refresh-Token) | Windows-Anmeldeinformationsverwaltung | eine Datei, die nur dein Benutzer lesen kann |

Pak-Mods werden als `Saved/Paks/NNN-name_P.pak` (NNN = Position in der Liste) abgelegt, Cooked-Mods unter `Saved/Cooked/WindowsNoEditor/`.

## Einschränkungen

- Mods, die ein *Integration Pak* brauchen (zum Beispiel WWCC), benötigen zum Erstellen weiterhin [Heilos' State of Decay 2 Mod Manager](https://www.nexusmods.com/stateofdecay2/mods/96).
- Die Regel für die Ladereihenfolge folgt der Pak-Priorität der Unreal Engine 4; lose Cooked-Dateien gelten als stärker als Paks.
- Der Schrift-Patch ergänzt nur Buchstaben für Sprachen mit lateinischer Schrift; er übersetzt das Spiel nicht. Erstelle ihn nach einem Spielupdate neu.

## Sicherheit und Datenschutz

- Keine Telemetrie und kein eigener Server: Die App spricht nur mit Nexus Mods. [PRIVACY.md](../PRIVACY.md) listet jede Verbindung und jede Datei, die sie anfasst.
- Wie die App dich schützt und wie du ein Problem meldest: [SECURITY.md](../SECURITY.md). Code-Signing: [CODE_SIGNING_POLICY.md](../CODE_SIGNING_POLICY.md). Lizenzen der Komponenten: [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).
- Änderungen jeder Version: [CHANGELOG.md](../CHANGELOG.md).

## Aus dem Quellcode bauen

Die App ist in Rust mit [Tauri 2](https://tauri.app) geschrieben. Benötigt wird die stabile Rust-Toolchain.

- Windows: `./build-windows.ps1` baut die App und – mit installiertem Inno Setup 6 – den Installer nach `dist/<version>/`.
- Linux-Pakete unter Windows: Docker Desktop starten und `./build-linux.ps1` ausführen.
- Linux-Pakete unter Linux: `installer/linux/build.sh` (benötigt `cargo install tauri-cli --version 2.13.0 --locked` und die in `installer/linux/Dockerfile` genannten WebKitGTK-4.1-Entwicklungspakete).
- Tests: `cargo test`.

## Übersetzungen

Die Oberflächentexte liegen in `ui/locales/<sprache>.json`. Um eine Sprache hinzuzufügen oder zu verbessern, kopiere `en.json`, übersetze die Werte und behalte alle `{Platzhalter}`; `cargo test` prüft, dass alle Dateien dieselben Schlüssel haben. Neue Sprachen werden in `LANGS` am Anfang von `ui/app.js` eingetragen.

## Lizenz

[Apache License 2.0](../LICENSE). Dieses Projekt steht in keiner Verbindung zu Undead Labs, Microsoft oder Nexus Mods und wird von ihnen nicht unterstützt.
