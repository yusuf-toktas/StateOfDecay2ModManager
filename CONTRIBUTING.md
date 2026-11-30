# Contributing

Thanks for helping! Bug reports, translations and pull requests are welcome.

## Reporting bugs

Open an [issue](https://github.com/yusuf-toktas/StateOfDecay2ModManager/issues) with the app version (Settings → How it works), your system, what you did and what happened. Security problems go through [SECURITY.md](SECURITY.md) instead.

## Building and testing

You need the Rust toolchain from `rust-toolchain.toml` (rustup installs it automatically).

```sh
cargo test          # unit, integration and security tests (all must pass)
cargo build --release
```

- Windows installer and portable zip: `./build-windows.ps1` (Inno Setup 6) → `dist/<version>/windows/`
- Linux packages: `installer/linux/build.sh` on Linux, or `./build-linux.ps1` with Docker Desktop on Windows → `dist/<version>/linux/`
- `dist/<version>/SHA256SUMS.txt` is updated by both scripts.

To try a change without touching your installed copy, use a separate library: `SOD2MM_DATA=<empty folder>` (it also gets its own stored sign-in).

## Code

| File | What it does |
|---|---|
| `src/main.rs` | Window, commands called by the interface, start-up, installer flags |
| `src/store.rs` | Library, profiles, deployment into the game, conflicts |
| `src/archive.rs` | Safe archive extraction |
| `src/nexus.rs` | Nexus Mods API |
| `src/oauth.rs` | Sign in with Nexus Mods (OAuth 2.0 + PKCE) |
| `src/platform.rs` | Links, folders, `nxm://`, secret store, Steam paths |
| `src/pak.rs`, `src/font.rs`, `src/fontpatch.rs` | Unreal pak files and the font patch |
| `ui/` | The interface (plain HTML/CSS/JS, no build step) |

Guidelines:

- Keep changes small and focused, and match the style of the surrounding code.
- New logic gets a test; `cargo test` must pass on Windows and Linux (CI checks both).
- Anything that touches archives, paths, downloads, links, tokens or the installer is security-sensitive: explain in the pull request why it is safe, and add a test for the bad case.
- Don't add dependencies for things a few lines can do. New dependencies need an OSI-approved license accepted in `about.toml`; then run `installer/notices/generate.sh` to update `THIRD_PARTY_NOTICES.md`.
- Never commit secrets, tokens, API keys or personal data. CI runs a secret scan.
- The interface design (layout, colours, themes) is deliberate; discuss visual changes in an issue first.

## Translations

Interface texts are in `ui/locales/<language>.json`. Copy `en.json`, translate the values and keep every `{placeholder}`. `cargo test` checks that all files have the same keys and placeholders. New languages are listed in `LANGS` at the top of `ui/app.js`. The READMEs in `docs/` can be translated the same way.

## Pull requests

- One topic per pull request, with a short description of what and why.
- CI (tests, dependency audit, secret scan, dependency review) must be green.
- By contributing you agree that your work is licensed under the [Apache License 2.0](LICENSE), like the rest of the project.

Please be kind and constructive in issues and reviews.
