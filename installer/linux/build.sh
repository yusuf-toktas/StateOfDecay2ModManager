#!/usr/bin/env bash
# Builds the Linux packages (.deb, .rpm, .AppImage) into dist/<version>/linux and updates
# dist/<version>/SHA256SUMS.txt.
# Run natively from any folder (needs Rust, `cargo install tauri-cli --version 2.13.0 --locked` and the
# WebKitGTK 4.1 dev packages listed in the Dockerfile), or from Windows with build-linux.ps1 (Docker).
set -euo pipefail
cd "$(dirname "$0")/../.."
version=$(grep -m1 '^version = ' Cargo.toml | cut -d'"' -f2)
cargo test --release --locked
cargo tauri build --bundles deb,rpm,appimage -- --locked
out="${CARGO_TARGET_DIR:-target}/release/bundle"
dest="dist/$version/linux"
mkdir -p "$dest"
for f in "$out"/deb/*_"$version"_*.deb "$out"/rpm/*-"$version"-*.rpm "$out"/appimage/*_"$version"_*.AppImage; do
  b=$(basename "$f")
  cp "$f" "$dest/${b// /-}" # "SoD2 Mod Manager_2.2.0_amd64.deb" -> "SoD2-Mod-Manager_2.2.0_amd64.deb"
done
# sha256sum format with bare file names (as on the release page), sorted by name
(cd "dist/$version" && find . -type f ! -name SHA256SUMS.txt -print0 | xargs -0 sha256sum | sed -E 's#  \./(.*/)?#  #' | sort -k2 > SHA256SUMS.txt)
ls -la "$dest"
