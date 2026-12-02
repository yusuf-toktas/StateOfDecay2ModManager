# SoD2 Mod Manager

**English** · [Türkçe](docs/README.tr.md) · [Deutsch](docs/README.de.md) · [Français](docs/README.fr.md) · [Español](docs/README.es.md) · [Italiano](docs/README.it.md) · [Português (Brasil)](docs/README.pt-BR.md) · [Русский](docs/README.ru.md) · [Polski](docs/README.pl.md) · [Українська](docs/README.uk.md) · [Čeština](docs/README.cs.md) · [Nederlands](docs/README.nl.md) · [日本語](docs/README.ja.md) · [한국어](docs/README.ko.md) · [简体中文](docs/README.zh-CN.md) · [繁體中文](docs/README.zh-TW.md)

A desktop mod manager for **State of Decay 2** on Windows and Linux. Install mods by drag and drop, set the load order, see conflicts, switch profiles and download from Nexus Mods with one click.

<p align="center">
  <b>Join Our Official Community</b>
  <br>
  <i>Built by Survivors, for Survivors.</i>
</p>

<p align="center">
  <a href="https://discord.gg/64E36QMmmN">
    <img src="https://img.shields.io/badge/Discord-Survivor%20Forge-5865F2?style=for-the-badge&logo=discord&logoColor=white" alt="Join Survivor Forge on Discord">
  </a>
</p>

![My mods, dark theme](docs/screenshots/mods-dark.png)

## Features

- **Install** `.zip`, `.7z`, `.rar` or `.pak` files by dropping them on the window. Pak mods and loose *cooked* mods (`.uasset`) both work; cooked files are placed at the game's real paths automatically.
- **Load order** by dragging rows. When two mods change the same file, the one lower in the list wins.
- **Conflicts**: see which mod overrides which file, including paks you copied into the game by hand.
- **Profiles**: keep several mod sets and switch between them.
- **Nexus Mods**: pictures, descriptions, categories, update badges and a Discover tab work without an account. *Sign in with Nexus Mods* (in your browser, the app never sees your password) for one-click downloads and updates.
- **Safe by design**: mods stay in the manager's library and are hardlinked into the game. Files the manager didn't place are never deleted; anything that has to be overwritten is backed up first.
- **16 languages**, picked automatically from your system, with a light, dark or system theme.
- **Font patch for more languages**: the game's fonts lack Turkish ğ ş ı İ and most other accented letters. *Settings → Language support* adds all of Latin Extended-A (Turkish, Polish, Czech, Romanian, Hungarian, Croatian and more) to the game's own fonts, drawn in each font's style, and installs it as a mod you can turn off. It is built from your own game files, so no font files are passed around. Also available as a standalone tool: [SoD2 Font Patch](https://github.com/yusuf-toktas/StateOfDecay2FontPatch).

![Discover, light theme](docs/screenshots/discover-light.png)

## Download

Get the latest version from [Releases](https://github.com/yusuf-toktas/StateOfDecay2ModManager/releases/latest).

| System | File |
|---|---|
| Windows 10/11 (64-bit) | `SoD2ModManager-<version>-Setup.exe` |
| Windows 10/11, without installing | `SoD2ModManager-<version>-portable-x64.zip` |
| Debian, Ubuntu, Linux Mint | `SoD2-Mod-Manager_<version>_amd64.deb` |
| Fedora, openSUSE | `SoD2-Mod-Manager-<version>-1.x86_64.rpm` |
| Any Linux distribution | `SoD2-Mod-Manager_<version>_amd64.AppImage` |

- The Windows installer needs no administrator rights and installs Microsoft Edge WebView2 if it is missing (the portable zip needs it already installed, as on every Windows 11). The files are not code-signed yet ([code signing policy](CODE_SIGNING_POLICY.md)), so SmartScreen may warn on first start: choose *More info* → *Run anyway*.
- On Linux the `.deb` and `.rpm` packages pull in WebKitGTK 4.1 as a dependency; the AppImage brings its own.
- Every release is built by GitHub Actions and comes with `SHA256SUMS.txt`, an SBOM and signed build attestations: `sha256sum -c SHA256SUMS.txt --ignore-missing`, or `gh attestation verify <file> --repo yusuf-toktas/StateOfDecay2ModManager`.

## Usage

1. Start the game once so that its `Saved` folder exists, then open SoD2 Mod Manager. The game and `Saved` folders are detected automatically and can be changed in *Settings*.
2. Drop mod archives onto the window or press **Add mod**. Files downloaded from Nexus Mods are linked to their mod page automatically.
3. Drag rows to set the order and use the switches to turn mods on or off. Make changes while the game is closed.
4. For one-click downloads, open *Settings → Nexus Mods account*, press **Sign in with Nexus Mods**, allow access on the Nexus Mods page that opens in your browser, and turn on the `nxm://` option. (Sign-in is switched on as soon as Nexus Mods has registered the app; until then, download mods on the website and drop them into the app.)
   - **Premium accounts**: the *Download* and *Update* buttons install mods directly.
   - **Free accounts**: the mod's Nexus page opens; press **Mod Manager Download** there and the mod installs automatically. Nexus Mods doesn't allow direct downloads for free accounts.

| | Windows | Linux (Steam with Proton) |
|---|---|---|
| Mods are deployed to | `%LOCALAPPDATA%\StateOfDecay2\Saved`<br>Microsoft Store: `%LOCALAPPDATA%\Packages\Microsoft.Dayton_8wekyb3d8bbwe\LocalCache\Local\StateOfDecay2\Saved` | `…/steamapps/compatdata/495420/pfx/drive_c/users/steamuser/AppData/Local/StateOfDecay2/Saved` |
| Library and settings | `%LOCALAPPDATA%\SoD2ModManager` | `~/.local/share/sod2-mod-manager` |
| Nexus Mods sign-in (refresh token only) | Windows Credential Manager | a file only your user can read |

Pak mods are deployed as `Saved/Paks/NNN-name_P.pak` (NNN is the position in the list) and cooked mods under `Saved/Cooked/WindowsNoEditor/`.

## Limitations

- Mods that need an *integration pak* (for example WWCC) still need [Heilos' State of Decay 2 Mod Manager](https://www.nexusmods.com/stateofdecay2/mods/96) to build it.
- The load-order rule follows Unreal Engine 4's pak priority; loose cooked files are assumed to win over paks.
- The font patch only adds letters for Latin-script languages; it doesn't translate the game. Build it again after a game update.

## Security and privacy

- No telemetry and no server of its own: the app only talks to Nexus Mods. [PRIVACY.md](PRIVACY.md) lists every connection and every file it touches.
- How the app protects you and how to report a problem: [SECURITY.md](SECURITY.md). Code signing: [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md). Licenses of the components: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
- Changes in each version: [CHANGELOG.md](CHANGELOG.md).

## Building from source

The app is written in Rust with [Tauri 2](https://tauri.app). The Rust version is pinned in `rust-toolchain.toml` (rustup installs it automatically). See [CONTRIBUTING.md](CONTRIBUTING.md).

- Windows: `./build-windows.ps1` builds the app and, with Inno Setup 6 installed, the installer and the portable zip into `dist/<version>/windows/`.
- Linux packages on Windows: start Docker Desktop and run `./build-linux.ps1`.
- Linux packages on Linux: `installer/linux/build.sh` (needs `cargo install tauri-cli --version 2.13.0 --locked` and the WebKitGTK 4.1 development packages listed in `installer/linux/Dockerfile`). Output: `dist/<version>/linux/`.
- Tests: `cargo test`.
- Official releases are built by [GitHub Actions](.github/workflows/release.yml) from a version tag.

## Translations

The interface texts are in `ui/locales/<language>.json`. To add or improve a language, copy `en.json`, translate the values and keep every `{placeholder}`; `cargo test` checks that all files have the same keys. New languages are listed in `LANGS` at the top of `ui/app.js`.

## License

[Apache License 2.0](LICENSE). This project is not affiliated with or endorsed by Undead Labs, Microsoft or Nexus Mods.
