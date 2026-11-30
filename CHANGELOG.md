# Changelog

All notable changes to SoD2 Mod Manager. Versions follow [Semantic Versioning](https://semver.org).

## [2.2.0] - 2026-12-01

Security, sign-in and distribution update.

### Changed
- **Sign in with Nexus Mods** replaces personal API keys, as Nexus Mods asked: OAuth 2.0 with PKCE in your default browser, automatic token refresh, sign-out that revokes the app's access, Free/Premium detection. The app never sees your password. Sign-in is switched on as soon as Nexus Mods has registered the app (it needs the app's own client ID); until then, mods can still be downloaded on the website and dropped into the app.
- Only the OAuth refresh token is stored (Windows Credential Manager, or a file only your user can read on Linux); access tokens stay in memory.
- The personal API key saved by older versions is deleted from the computer on the first start (you are told once). A test or portable library (`SOD2MM_DATA`) gets its own stored sign-in and never touches the installed app's.
- The Windows app and installer now carry complete version information (product, publisher, copyright, version).

### Fixed
- **Web links and the Download button opened the Documents folder** instead of the browser on current Windows 11 builds. Links were handed to `explorer.exe`, which no longer opens URLs there; they now go through `ShellExecuteW`, the documented Windows way, and `xdg-open` on Linux. Folder buttons open only existing folders. Launching the game through Steam uses the same route.
- Links clicked with the middle mouse button, and any navigation or new window inside the app, now go to the system browser instead of being ignored or opened in the app.
- AppImage: links open in a browser that doesn't inherit the AppImage's GTK/library paths (which could make it fail to start).
- Linux `nxm://` registration quotes the program path correctly in the desktop entry (paths with `$`, `` ` ``, `"`, `\` or `%`).

### Security
- `.rar` files are passed to the system extractor only when they really are RAR archives (signature check), so a renamed tar/cpio/ISO file can't reach it.
- Corrupt or hostile pak indexes can no longer request huge memory allocations; the font patch is written to a temporary file and renamed, so the game never sees a half-written pak.
- Stricter Content Security Policy (no `http:` images, no `object`, `base-uri` or form targets) and the minimum Tauri permissions (only listening to the app's own events).
- Settings coming from the interface are validated.
- The Windows build checks the Microsoft signature of the bundled WebView2 installer and pins the downloaded Inno Setup translations by commit and SHA-256.
- Updated `sha2` 0.11.2 (yanked) to 0.11.3. `cargo audit`: no known vulnerabilities.

### Added
- Portable Windows zip (no installer) next to the installer.
- GitHub Actions: tests on Windows and Linux, RustSec audit, gitleaks secret scan, dependency review, Dependabot; release builds on GitHub-hosted runners with `SHA256SUMS.txt`, a CycloneDX SBOM and signed build-provenance and SBOM attestations; Authenticode signing through SignPath, ready to switch on.
- Pinned Rust toolchain (`rust-toolchain.toml`) and `tauri-cli` version for reproducible builds.
- `SECURITY.md`, `PRIVACY.md`, `CODE_SIGNING_POLICY.md`, `CONTRIBUTING.md`, `THIRD_PARTY_NOTICES.md` (shipped with the app) and this changelog.
- New interface texts in all 16 languages.

### Removed
- The personal API key field and every instruction about API keys.

## [2.1.0] - 2026-11-30

### Added
- Font patch: *Settings → Language support* adds Turkish and all of Latin Extended-A to the game's own fonts, built from the player's game files and installed as a mod.

## [2.0.0] - 2026-11-30

First public release: drag-and-drop install of `.zip`, `.7z`, `.rar` and `.pak` mods, load order, conflict view, profiles, Nexus Mods information, Discover and downloads, 16 languages, light and dark themes, Windows and Linux packages.

[2.2.0]: https://github.com/yusuf-toktas/StateOfDecay2ModManager/releases/tag/v2.2.0
[2.1.0]: https://github.com/yusuf-toktas/StateOfDecay2ModManager/releases/tag/v2.1.0
[2.0.0]: https://github.com/yusuf-toktas/StateOfDecay2ModManager/releases/tag/v2.0.0
