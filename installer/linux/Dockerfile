# Linux build image for SoD2 Mod Manager.
# Ubuntu 22.04 (glibc 2.35) so the packages also run on older current distros.
FROM ubuntu:22.04
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install -y --no-install-recommends \
      build-essential ca-certificates curl wget file pkg-config patchelf xdg-utils \
      libwebkit2gtk-4.1-dev libgtk-3-dev libsoup-3.0-dev libjavascriptcoregtk-4.1-dev \
      libxdo-dev libssl-dev librsvg2-dev \
    && rm -rf /var/lib/apt/lists/*
RUN curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain 1.99.1
ENV PATH=/root/.cargo/bin:$PATH
RUN cargo install tauri-cli --version 2.13.0 --locked
# linuxdeploy (AppImage) runs without FUSE inside the container; Linux build output stays out of the Windows target/
ENV APPIMAGE_EXTRACT_AND_RUN=1 CARGO_TARGET_DIR=/target
WORKDIR /src
ENTRYPOINT ["bash", "installer/linux/build.sh"]
