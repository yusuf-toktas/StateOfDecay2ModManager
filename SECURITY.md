# Security policy

## Supported versions

Only the latest release gets security fixes. Please update before reporting.

| Version | Supported |
|---|---|
| 2.2.x | Yes |
| < 2.2 | No (these versions used personal Nexus Mods API keys) |

## Reporting a vulnerability

Please report security problems privately through GitHub: **[Report a vulnerability](https://github.com/yusuf-toktas/StateOfDecay2ModManager/security/advisories/new)** (Security tab → *Report a vulnerability*). Don't open a public issue for them.

Include the version, your operating system, the steps to reproduce and, if possible, a sample file. You'll get an answer within seven days. Fixes are released as soon as possible and credited in the changelog unless you prefer otherwise.

## How the app protects you

**Mod archives and files**
- `.zip` and `.7z` are extracted with pure-Rust readers. Entries with absolute paths, drive letters or `..` are refused; symbolic links are skipped.
- Every extraction is capped at 16 GiB and 200,000 entries (zip bomb protection); the zip cap counts the bytes really written.
- `.rar` (which has no open-source Rust reader) goes to the system's `tar`/`bsdtar`, `unrar` or `7z`, held to the same caps, and only when the file really starts with a RAR signature, so a renamed tar, cpio or ISO file can't reach those tools.
- File names that come from the network are cleaned (no separators, drive letters, alternate data streams, `.`/`..` or Windows device names).
- The manager only removes files it placed itself (it keeps a list with size and time stamps). A file it didn't place, or one changed by hand, is moved to a backup folder, never deleted.

**Network and account**
- All connections use HTTPS with certificate checks (rustls with the Mozilla root store); download links must be HTTPS.
- "Sign in with Nexus Mods" uses OAuth 2.0 with PKCE (S256) and a random `state`. The browser returns to a one-shot listener bound to `127.0.0.1` only; requests with the wrong `state` are refused.
- Only the refresh token is stored, in the Windows Credential Manager or a file only your user can read (Linux). Access tokens stay in memory. *Sign out* revokes the tokens at Nexus Mods. Tokens are only sent to `users.nexusmods.com` and `api.nexusmods.com`.
- Personal API keys of older versions are deleted from the computer on the first start of 2.2.0.

**The app itself**
- The interface can only load the app's own files (strict Content Security Policy: no remote scripts, no inline scripts). Any navigation away from the app or new window is blocked and http(s) links go to the default browser.
- Links are opened with the operating system's documented API (Windows `ShellExecuteW`, Linux `xdg-open`) and only `http`/`https` links are accepted; folders are opened only when they exist.
- The interface has only the permissions it needs (listening to the app's own events); everything else goes through a small set of app commands that check their input.
- The Windows installer needs no administrator rights. It bundles Microsoft's WebView2 installer, whose Microsoft signature is checked when the installer is built.

## Build and release integrity

- Releases are built by GitHub Actions on GitHub-hosted runners from a version tag ([release.yml](.github/workflows/release.yml)), with the Rust toolchain and `Cargo.lock` pinned.
- Every push runs the tests on Windows and Linux, a RustSec dependency audit, a secret scan (gitleaks) and, for pull requests, a dependency review. Third-party GitHub Actions are pinned to full commit SHAs and kept current by Dependabot.
- Each release includes `SHA256SUMS.txt`, a CycloneDX SBOM, and signed build-provenance and SBOM attestations (Sigstore). Verify a download with:

  ```sh
  sha256sum -c SHA256SUMS.txt --ignore-missing
  gh attestation verify SoD2ModManager-<version>-Setup.exe --repo yusuf-toktas/StateOfDecay2ModManager
  ```
- Windows code signing: see [CODE_SIGNING_POLICY.md](CODE_SIGNING_POLICY.md).

## Known limitations

- Windows releases are not Authenticode-signed yet (the SignPath Foundation application is pending), so SmartScreen may warn.
- On Linux the refresh token is kept in a file readable only by your user, not in the desktop keyring.
- `.rar` extraction depends on a system tool and its own security.
- `cargo audit` reports no known vulnerabilities. It lists some indirect Linux-only dependencies as unmaintained (`proc-macro-error` and `glib` from Tauri's GTK 3 stack, `zvariant`/`zbus_names` from the single-instance plugin's D-Bus code) and `glib` 0.18 as unsound in `VariantStrIter`, which this app doesn't use. `chrono` is flagged too but is only listed in `Cargo.lock`, not compiled. They are updated as soon as Tauri moves on.
