#!/usr/bin/env bash
# Builds the Linux packages (.deb, .rpm, .AppImage) into dist/.
# Run natively from any folder (needs Rust, `cargo install tauri-cli --version "^2"` and the
# WebKitGTK 4.1 dev packages listed in the Dockerfile), or from Windows with build-linux.ps1 (Docker).
set -euo pipefail
cd "$(dirname "$0")/../.."
cargo test --release
cargo tauri build --bundles deb,rpm,appimage
out="${CARGO_TARGET_DIR:-target}/release/bundle"
mkdir -p dist
for f in "$out"/deb/*.deb "$out"/rpm/*.rpm "$out"/appimage/*.AppImage; do
  b=$(basename "$f")
  cp "$f" "dist/${b// /-}" # "SoD2 Mod Manager_2.0.0_amd64.deb" -> "SoD2-Mod-Manager_2.0.0_amd64.deb"
done
ls -la dist
