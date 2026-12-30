# Imagen de desarrollo: docker build -t lumequota-dev scripts
ARG BASE=rust:1.100.0-bookworm
FROM ${BASE}
RUN rustup target add x86_64-pc-windows-msvc aarch64-apple-darwin \
 && rustup component add clippy rustfmt
RUN apt-get update && apt-get install -y --no-install-recommends \
      xvfb xdotool openbox picom x11-utils x11-xserver-utils imagemagick \
      dbus dbus-x11 procps fonts-dejavu-core desktop-file-utils file jq minisign \
 && rm -rf /var/lib/apt/lists/*
RUN cargo install --locked cargo-deny --root /opt/tools
RUN cargo install --locked cargo-packager --version 0.11.8 --root /opt/tools
RUN cargo install --locked resvg --version 0.45.1 --root /opt/tools
RUN apt-get update && apt-get install -y --no-install-recommends libxkbcommon-x11-0 \
 && rm -rf /var/lib/apt/lists/*
ENV PATH=/opt/tools/bin:$PATH
