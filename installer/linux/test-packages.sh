#!/usr/bin/env bash
# Installs a built package in a clean container and checks it: files, dependencies, the CLI
# path and a 10-second GUI start under Xvfb. Run inside the target distribution's container:
#   docker run --rm -v "$PWD/dist/<version>/linux:/pkgs:ro" -v "$PWD/installer/linux:/t:ro" ubuntu:24.04 bash /t/test-packages.sh deb
#   docker run --rm -v ... fedora:latest bash /t/test-packages.sh rpm
#   docker run --rm -v ... ubuntu:22.04 bash /t/test-packages.sh appimage
set -euo pipefail
kind="$1"
export SOD2MM_DATA=/tmp/sod2mm-data HOME=/root
case "$kind" in
  deb)
    export DEBIAN_FRONTEND=noninteractive
    apt-get update -qq
    apt-get install -y -qq /pkgs/*.deb xvfb xauth >/dev/null
    dpkg -L sod2-mod-manager | grep -E 'bin/|\.desktop$|icons/.*128x128'
    bin=/usr/bin/sod2-mod-manager ;;
  rpm)
    dnf install -y -q /pkgs/*.rpm xorg-x11-server-Xvfb xauth >/dev/null
    rpm -ql sod2-mod-manager | grep -E 'bin/|\.desktop$|icons/.*128x128'
    bin=/usr/bin/sod2-mod-manager ;;
  appimage)
    export DEBIAN_FRONTEND=noninteractive
    apt-get update -qq
    apt-get install -y -qq xvfb xauth libfuse2 >/dev/null || true
    cp /pkgs/*.AppImage /tmp/app.AppImage && chmod +x /tmp/app.AppImage
    cd /tmp && ./app.AppImage --appimage-extract >/dev/null
    bin=/tmp/squashfs-root/AppRun ;;
esac
echo "== dependencies resolve"
[ "$kind" = appimage ] || ! ldd "$bin" | grep 'not found'
echo "== CLI path (installer flags) runs: $("$bin" --purge && echo ok)"
echo "== GUI starts under Xvfb (still running after 10 s = ok)"
set +e
timeout 10 xvfb-run -a "$bin" >/tmp/gui.log 2>&1
code=$?
set -e
tail -5 /tmp/gui.log
[ "$code" = 124 ] && echo "GUI ok (exit $code from timeout)" || { echo "GUI exited early with $code"; exit 1; }
ls "$SOD2MM_DATA"
