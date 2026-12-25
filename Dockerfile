FROM rust:1-bookworm

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        gcc-mingw-w64-x86-64 \
        binutils-mingw-w64-x86-64 \
    && rm -rf /var/lib/apt/lists/* \
    && rustup target add x86_64-pc-windows-gnu

WORKDIR /workspace
ENV CARGO_TARGET_DIR=/tmp/cargo-target

CMD ["sh", "-c", "cargo build --release --target x86_64-pc-windows-gnu && cp /tmp/cargo-target/x86_64-pc-windows-gnu/release/hola-mundo-rust.exe /out/hola-mundo-rust.exe"]
