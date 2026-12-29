#!/bin/sh
# Compiles src/ to web/cube-rust.wasm. Needs `rustup target add wasm32-unknown-unknown`.
set -eu
cd "$(dirname "$0")"
# Panic messages carry source paths; keep your home folder out of a public file.
RUSTFLAGS="--remap-path-prefix=$HOME=~" cargo build --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/rubik.wasm ../web/cube-rust.wasm
ls -l ../web/cube-rust.wasm
