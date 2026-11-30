# SoD2 Mod Manager

[English](../README.md) · [Türkçe](README.tr.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · [Русский](README.ru.md) · [Polski](README.pl.md) · [Українська](README.uk.md) · **Čeština** · [Nederlands](README.nl.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md)

Správce modů pro **State of Decay 2** ve Windows a Linuxu. Instalujte mody přetažením, nastavujte pořadí načítání, sledujte konflikty, přepínejte profily a stahujte z Nexus Mods jedním kliknutím.

![Moje mody, tmavý motiv](screenshots/mods-dark.png)

## Funkce

- **Instalace** souborů `.zip`, `.7z`, `.rar` nebo `.pak` přetažením do okna. Fungují mody pak i volné mody *cooked* (`.uasset`); soubory cooked se automaticky umístí na skutečné cesty hry.
- **Pořadí načítání** přetahováním řádků. Když dva mody mění stejný soubor, vyhrává ten, který je v seznamu níž.
- **Konflikty**: uvidíte, který mod přepisuje který soubor, včetně paků zkopírovaných do hry ručně.
- **Profily**: mějte více sad modů a přepínejte mezi nimi.
- **Nexus Mods**: obrázky, popisy, kategorie, upozornění na aktualizace a karta „Objevovat“ fungují bez účtu. Pro stahování a aktualizace jedním kliknutím se *přihlaste přes Nexus Mods* (v prohlížeči; aplikace vaše heslo nikdy nevidí).
- **Bezpečnost**: mody zůstávají v knihovně správce a do hry se propojují pevnými odkazy. Soubory, které správce neumístil, se nikdy nemažou; vše, co je potřeba přepsat, se nejdříve zálohuje.
- **16 jazyků** vybíraných automaticky podle systému, se světlým, tmavým nebo systémovým motivem.
- **Záplata písem pro další jazyky**: písmům hry chybí turecká písmena ğ ş ı İ a většina dalších písmen s diakritikou. *Nastavení → Podpora jazyků* přidá do vlastních písem hry celou rozšířenou latinku A (turečtina, polština, čeština, rumunština, maďarština, chorvatština a další) ve stylu každého písma a nainstaluje ji jako mod, který můžete vypnout. Záplata vzniká z vašich vlastních herních souborů, takže se žádné soubory písem nešíří.

![Objevovat, světlý motiv](screenshots/discover-light.png)

## Stažení

Nejnovější verzi najdete v [Releases](https://github.com/yusuf-toktas/StateOfDecay2ModManager/releases/latest).

| Systém | Soubor |
|---|---|
| Windows 10/11 (64bitový) | `SoD2ModManager-<verze>-Setup.exe` |
| Windows 10/11, bez instalace | `SoD2ModManager-<verze>-portable-x64.zip` |
| Debian, Ubuntu, Linux Mint | `SoD2-Mod-Manager_<verze>_amd64.deb` |
| Fedora, openSUSE | `SoD2-Mod-Manager-<verze>-1.x86_64.rpm` |
| Libovolná distribuce Linuxu | `SoD2-Mod-Manager_<verze>_amd64.AppImage` |

- Instalátor pro Windows nepotřebuje oprávnění správce a nainstaluje Microsoft Edge WebView2, pokud chybí (přenosný zip potřebuje, aby už byl nainstalovaný, jako v každých Windows 11). Soubory zatím nejsou podepsané ([zásady podepisování kódu](../CODE_SIGNING_POLICY.md)), takže SmartScreen může při prvním spuštění zobrazit varování: zvolte *Další informace* → *Přesto spustit*.
- V Linuxu balíčky `.deb` a `.rpm` nainstalují WebKitGTK 4.1 jako závislost; AppImage si nese vlastní.
- Každou verzi sestavuje GitHub Actions a obsahuje `SHA256SUMS.txt`, SBOM a podepsaná osvědčení o sestavení: `sha256sum -c SHA256SUMS.txt --ignore-missing` nebo `gh attestation verify <soubor> --repo yusuf-toktas/StateOfDecay2ModManager`.

## Použití

1. Spusťte hru jednou, aby vznikla složka `Saved`, a pak otevřete SoD2 Mod Manager. Složky hry a `Saved` se najdou automaticky a v *Nastavení* je lze změnit.
2. Přetáhněte archivy modů do okna nebo klikněte na **Přidat mod**. Soubory stažené z Nexus Mods se automaticky propojí se stránkou modu.
3. Přetahováním řádků nastavte pořadí a přepínači mody zapínejte nebo vypínejte. Změny dělejte při zavřené hře.
4. Pro stahování jedním kliknutím otevřete *Nastavení → Účet Nexus Mods*, stiskněte **Přihlásit se přes Nexus Mods**, povolte přístup na stránce Nexus Mods, která se otevře v prohlížeči, a zapněte možnost `nxm://`. (Přihlášení se zapne, jakmile Nexus Mods aplikaci zaregistruje; do té doby stahujte mody na webu a přetáhněte je do aplikace.)
   - **Účty Premium**: tlačítka *Stáhnout* a *Aktualizovat* instalují mody přímo.
   - **Bezplatné účty**: otevře se stránka modu na Nexusu; klikněte tam na **Mod Manager Download** a mod se nainstaluje automaticky. Nexus Mods bezplatným účtům přímé stahování nepovoluje.

| | Windows | Linux (Steam s Protonem) |
|---|---|---|
| Kam se mody instalují | `%LOCALAPPDATA%\StateOfDecay2\Saved`<br>Microsoft Store: `%LOCALAPPDATA%\Packages\Microsoft.Dayton_8wekyb3d8bbwe\LocalCache\Local\StateOfDecay2\Saved` | `…/steamapps/compatdata/495420/pfx/drive_c/users/steamuser/AppData/Local/StateOfDecay2/Saved` |
| Knihovna a nastavení | `%LOCALAPPDATA%\SoD2ModManager` | `~/.local/share/sod2-mod-manager` |
| Přihlášení k Nexus Mods (jen obnovovací token) | Správce pověření systému Windows | soubor, který může číst jen váš uživatel |

Mody pak se umisťují jako `Saved/Paks/NNN-nazev_P.pak` (NNN je pozice v seznamu) a mody cooked do `Saved/Cooked/WindowsNoEditor/`.

## Omezení

- Mody, které potřebují *integration pak* (například WWCC), k jeho vytvoření stále vyžadují [State of Decay 2 Mod Manager od Heilose](https://www.nexusmods.com/stateofdecay2/mods/96).
- Pravidlo pořadí načítání vychází z priority paků v Unreal Engine 4; předpokládá se, že volné soubory cooked mají přednost před paky.
- Záplata písem přidává písmena jen pro jazyky psané latinkou; hru nepřekládá. Po aktualizaci hry ji vytvořte znovu.

## Zabezpečení a soukromí

- Žádná telemetrie ani vlastní server: aplikace komunikuje jen s Nexus Mods. [PRIVACY.md](../PRIVACY.md) uvádí každé spojení a každý soubor, se kterým pracuje.
- Jak vás aplikace chrání a jak nahlásit problém: [SECURITY.md](../SECURITY.md). Podepisování kódu: [CODE_SIGNING_POLICY.md](../CODE_SIGNING_POLICY.md). Licence komponent: [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).
- Změny v jednotlivých verzích: [CHANGELOG.md](../CHANGELOG.md).

## Sestavení ze zdrojového kódu

Aplikace je napsaná v Rustu s [Tauri 2](https://tauri.app). Potřebujete stabilní sadu nástrojů Rust.

- Windows: `./build-windows.ps1` sestaví aplikaci a s nainstalovaným Inno Setup 6 i instalátor do `dist/<version>/`.
- Balíčky pro Linux ve Windows: spusťte Docker Desktop a pak `./build-linux.ps1`.
- Balíčky pro Linux v Linuxu: `installer/linux/build.sh` (vyžaduje `cargo install tauri-cli --version 2.13.0 --locked` a vývojové balíčky WebKitGTK 4.1 uvedené v `installer/linux/Dockerfile`).
- Testy: `cargo test`.

## Překlady

Texty rozhraní jsou v `ui/locales/<jazyk>.json`. Chcete-li přidat nebo vylepšit jazyk, zkopírujte `en.json`, přeložte hodnoty a zachovejte všechny `{zástupné_symboly}`; `cargo test` kontroluje, že všechny soubory mají stejné klíče. Nové jazyky se přidávají do `LANGS` na začátku `ui/app.js`.

## Licence

[Licence Apache 2.0](../LICENSE). Tento projekt není spojen se společnostmi Undead Labs, Microsoft ani Nexus Mods a není jimi schválen.
