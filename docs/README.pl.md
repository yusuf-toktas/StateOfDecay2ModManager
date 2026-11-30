# SoD2 Mod Manager

[English](../README.md) · [Türkçe](README.tr.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Italiano](README.it.md) · [Português (Brasil)](README.pt-BR.md) · [Русский](README.ru.md) · **Polski** · [Українська](README.uk.md) · [Čeština](README.cs.md) · [Nederlands](README.nl.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md)

Menedżer modów do **State of Decay 2** dla Windows i Linuksa. Instaluj mody metodą przeciągnij i upuść, ustawiaj kolejność wczytywania, sprawdzaj konflikty, przełączaj profile i pobieraj z Nexus Mods jednym kliknięciem.

![Moje mody, ciemny motyw](screenshots/mods-dark.png)

## Funkcje

- **Instalacja** plików `.zip`, `.7z`, `.rar` lub `.pak` przez upuszczenie ich w oknie. Działają zarówno mody pak, jak i luźne mody *cooked* (`.uasset`); pliki cooked trafiają automatycznie do prawdziwych ścieżek gry.
- **Kolejność wczytywania** przez przeciąganie wierszy. Gdy dwa mody zmieniają ten sam plik, wygrywa ten niżej na liście.
- **Konflikty**: widać, który mod nadpisuje który plik, także w przypadku paków skopiowanych do gry ręcznie.
- **Profile**: trzymaj kilka zestawów modów i przełączaj się między nimi.
- **Nexus Mods**: obrazy, opisy, kategorie, oznaczenia aktualizacji i karta „Odkrywaj” działają bez konta. Aby pobierać i aktualizować jednym kliknięciem, *zaloguj się przez Nexus Mods* (w przeglądarce; aplikacja nigdy nie widzi Twojego hasła).
- **Bezpieczeństwo**: mody zostają w bibliotece menedżera i są dowiązywane do gry dowiązaniami twardymi. Pliki, których menedżer nie umieścił, nigdy nie są usuwane; wszystko, co trzeba nadpisać, najpierw trafia do kopii zapasowej.
- **16 języków** wybieranych automatycznie według systemu, z motywem jasnym, ciemnym lub systemowym.
- **Łatka czcionek dla kolejnych języków**: w czcionkach gry brakuje tureckich liter ğ ş ı İ i większości innych liter ze znakami diakrytycznymi. *Ustawienia → Obsługa języków* dodaje do czcionek gry cały zakres Latin Extended-A (turecki, polski, czeski, rumuński, węgierski, chorwacki i inne) w stylu każdej czcionki i instaluje go jako mod, który można wyłączyć. Łatka jest tworzona z plików gry na tym komputerze, więc żadne pliki czcionek nie są rozpowszechniane.

![Odkrywaj, jasny motyw](screenshots/discover-light.png)

## Pobieranie

Najnowszą wersję znajdziesz w [Releases](https://github.com/yusuf-toktas/StateOfDecay2ModManager/releases/latest).

| System | Plik |
|---|---|
| Windows 10/11 (64-bit) | `SoD2ModManager-<wersja>-Setup.exe` |
| Windows 10/11, bez instalacji | `SoD2ModManager-<wersja>-portable-x64.zip` |
| Debian, Ubuntu, Linux Mint | `SoD2-Mod-Manager_<wersja>_amd64.deb` |
| Fedora, openSUSE | `SoD2-Mod-Manager-<wersja>-1.x86_64.rpm` |
| Dowolna dystrybucja Linuksa | `SoD2-Mod-Manager_<wersja>_amd64.AppImage` |

- Instalator dla Windows nie wymaga uprawnień administratora i instaluje Microsoft Edge WebView2, jeśli go brakuje (wersja przenośna zip wymaga, by był już zainstalowany, jak w każdym Windows 11). Pliki nie są jeszcze podpisane ([zasady podpisywania kodu](../CODE_SIGNING_POLICY.md)), więc przy pierwszym uruchomieniu SmartScreen może wyświetlić ostrzeżenie: wybierz *Więcej informacji* → *Uruchom mimo to*.
- W Linuksie pakiety `.deb` i `.rpm` instalują WebKitGTK 4.1 jako zależność; AppImage ma własną kopię.
- Każda wersja jest budowana przez GitHub Actions i zawiera `SHA256SUMS.txt`, SBOM oraz podpisane poświadczenia kompilacji: `sha256sum -c SHA256SUMS.txt --ignore-missing` lub `gh attestation verify <plik> --repo yusuf-toktas/StateOfDecay2ModManager`.

## Użycie

1. Uruchom grę raz, aby powstał jej folder `Saved`, a następnie otwórz SoD2 Mod Manager. Foldery gry i `Saved` są wykrywane automatycznie i można je zmienić w *Ustawieniach*.
2. Upuść archiwa modów w oknie lub kliknij **Dodaj mod**. Pliki pobrane z Nexus Mods są automatycznie wiązane ze stroną modu.
3. Przeciągaj wiersze, aby ustawić kolejność, i włączaj lub wyłączaj mody przełącznikami. Wprowadzaj zmiany przy zamkniętej grze.
4. Aby pobierać jednym kliknięciem, otwórz *Ustawienia → Konto Nexus Mods*, kliknij **Zaloguj się przez Nexus Mods**, zezwól na dostęp na stronie Nexus Mods, która otworzy się w przeglądarce, i włącz opcję `nxm://`. (Logowanie zostanie włączone, gdy tylko Nexus Mods zarejestruje aplikację; do tego czasu pobieraj mody ze strony i upuszczaj je w aplikacji).
   - **Konta Premium**: przyciski *Pobierz* i *Aktualizuj* instalują mody bezpośrednio.
   - **Darmowe konta**: otwiera się strona modu w Nexus; kliknij tam **Mod Manager Download**, a mod zainstaluje się automatycznie. Nexus Mods nie pozwala darmowym kontom na bezpośrednie pobieranie.

| | Windows | Linux (Steam z Protonem) |
|---|---|---|
| Gdzie trafiają mody | `%LOCALAPPDATA%\StateOfDecay2\Saved`<br>Microsoft Store: `%LOCALAPPDATA%\Packages\Microsoft.Dayton_8wekyb3d8bbwe\LocalCache\Local\StateOfDecay2\Saved` | `…/steamapps/compatdata/495420/pfx/drive_c/users/steamuser/AppData/Local/StateOfDecay2/Saved` |
| Biblioteka i ustawienia | `%LOCALAPPDATA%\SoD2ModManager` | `~/.local/share/sod2-mod-manager` |
| Logowanie Nexus Mods (tylko token odświeżania) | Menedżer poświadczeń systemu Windows | plik, który może odczytać tylko Twój użytkownik |

Mody pak są umieszczane jako `Saved/Paks/NNN-nazwa_P.pak` (NNN to pozycja na liście), a mody cooked w `Saved/Cooked/WindowsNoEditor/`.

## Ograniczenia

- Mody wymagające *integration pak* (np. WWCC) nadal potrzebują [State of Decay 2 Mod Manager od Heilosa](https://www.nexusmods.com/stateofdecay2/mods/96), aby go utworzyć.
- Reguła kolejności wczytywania opiera się na priorytecie paków w Unreal Engine 4; zakłada się, że luźne pliki cooked wygrywają z pakami.
- Łatka czcionek dodaje litery tylko dla języków zapisywanych alfabetem łacińskim; nie tłumaczy gry. Po aktualizacji gry utwórz ją ponownie.

## Bezpieczeństwo i prywatność

- Bez telemetrii i bez własnego serwera: aplikacja komunikuje się tylko z Nexus Mods. [PRIVACY.md](../PRIVACY.md) wymienia każde połączenie i każdy plik, którego dotyka.
- Jak aplikacja Cię chroni i jak zgłosić problem: [SECURITY.md](../SECURITY.md). Podpisywanie kodu: [CODE_SIGNING_POLICY.md](../CODE_SIGNING_POLICY.md). Licencje komponentów: [THIRD_PARTY_NOTICES.md](../THIRD_PARTY_NOTICES.md).
- Zmiany w każdej wersji: [CHANGELOG.md](../CHANGELOG.md).

## Budowanie ze źródeł

Aplikacja jest napisana w Rust z użyciem [Tauri 2](https://tauri.app). Potrzebny jest stabilny zestaw narzędzi Rust.

- Windows: `./build-windows.ps1` buduje aplikację oraz, jeśli zainstalowano Inno Setup 6, instalator w `dist/<version>/`.
- Pakiety dla Linuksa w Windows: uruchom Docker Desktop i wykonaj `./build-linux.ps1`.
- Pakiety dla Linuksa w Linuksie: `installer/linux/build.sh` (wymaga `cargo install tauri-cli --version 2.13.0 --locked` oraz pakietów deweloperskich WebKitGTK 4.1 wymienionych w `installer/linux/Dockerfile`).
- Testy: `cargo test`.

## Tłumaczenia

Teksty interfejsu znajdują się w `ui/locales/<język>.json`. Aby dodać lub poprawić język, skopiuj `en.json`, przetłumacz wartości i zachowaj każdy `{symbol_zastępczy}`; `cargo test` sprawdza, czy wszystkie pliki mają te same klucze. Nowe języki dopisuje się do `LANGS` na początku `ui/app.js`.

## Licencja

[Licencja Apache 2.0](../LICENSE). Projekt nie jest powiązany z Undead Labs, Microsoft ani Nexus Mods ani przez nie wspierany.
