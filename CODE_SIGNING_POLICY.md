# Code signing policy

## Status

**Windows releases up to and including 2.2.0 are not code-signed.** The project is applying to the [SignPath Foundation](https://signpath.org) open-source program for a free Authenticode certificate. The release workflow is ready: as soon as the application is accepted and the repository is connected, every Windows release is signed automatically.

After acceptance this page and the README will say:

> Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org)

Until then, check downloads with `SHA256SUMS.txt` and the build attestations (see below).

## What gets signed

| File | Signed |
|---|---|
| `sod2-mod-manager.exe` (the app, also inside the portable zip and the installer) | Authenticode, SHA-256, RFC 3161 timestamp |
| `SoD2ModManager-<version>-Setup.exe` (the installer, built from the signed app) | Authenticode, SHA-256, RFC 3161 timestamp |
| Linux `.deb`, `.rpm`, `.AppImage` | Not Authenticode (a Windows format). Covered by `SHA256SUMS.txt` and the signed build-provenance attestations. |

With a SignPath Foundation certificate, Windows shows **SignPath Foundation** as the publisher.

## How signing works

- Only files built by the [release workflow](.github/workflows/release.yml) on GitHub-hosted runners from a version tag of this repository are signed. Nothing built on a personal computer is ever signed.
- The workflow uploads the unsigned build as a GitHub artifact; SignPath verifies its origin (repository, tag/branch, commit and build job) before signing.
- Every release is approved by hand by an approver before it is signed.
- The signing key is kept by SignPath in a hardware security module. No certificate, key or signing token is stored in this repository; the SignPath API token is an encrypted GitHub secret.
- The workflow checks every signature (valid chain and timestamp) before it publishes anything. Product name (`SoD2 Mod Manager`), version and publisher metadata are set in every file and enforced by the SignPath artifact configurations in [`.signpath/artifact-configurations`](.signpath/artifact-configurations).

## Team

| Role | Members |
|---|---|
| Committers and reviewers | [yusuf-toktas](https://github.com/yusuf-toktas) |
| Approvers | [yusuf-toktas](https://github.com/yusuf-toktas) |

All members must use multi-factor authentication for GitHub and SignPath.

## Privacy

See [PRIVACY.md](PRIVACY.md). The app only contacts Nexus Mods, for the features described there; it has no telemetry.

## Verify a download

```powershell
# Windows: Authenticode signature (once releases are signed)
Get-AuthenticodeSignature .\SoD2ModManager-2.2.0-Setup.exe | Format-List Status, SignerCertificate, TimeStamperCertificate
# any system: checksum and build provenance
Get-FileHash .\SoD2ModManager-2.2.0-Setup.exe -Algorithm SHA256    # compare with SHA256SUMS.txt
gh attestation verify .\SoD2ModManager-2.2.0-Setup.exe --repo yusuf-toktas/StateOfDecay2ModManager
```

## Reporting

Report a signed file that misbehaves to the maintainers through [SECURITY.md](SECURITY.md); suspected misuse of the certificate can also go to SignPath (support@signpath.io).
