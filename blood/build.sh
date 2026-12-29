#!/bin/sh
# Compiles src/ to web/cube-blood.wasm. Needs Blood 0.0.26 and wasm-ld (Rust ships one; so does `brew install lld`).
set -eu
cd "$(dirname "$0")"
PATH="$HOME/.blood/bin:$PATH"
if [ -z "${BLOOD_WASM_LD:-}" ] && ! command -v wasm-ld >/dev/null; then
  BLOOD_WASM_LD="$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/^host: //p')/bin/gcc-ld/wasm-ld"
  export BLOOD_WASM_LD
fi
blood build cube.wasm.root --target wasm32-unknown-unknown --emit cdylib -o ../web/cube-blood.wasm
ls -l ../web/cube-blood.wasm
