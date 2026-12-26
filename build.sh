#!/bin/sh
# Needs: rustup target add wasm32-unknown-unknown
#        cargo install wasm-bindgen-cli --version 0.2.131
set -e
cd "$(dirname "$0")"
build() { # name, target features
  RUSTFLAGS="-C target-feature=$2" cargo build --release --lib --target wasm32-unknown-unknown --target-dir "target/$1"
  wasm-bindgen --target web --no-typescript --out-dir "web/$1" "target/$1/wasm32-unknown-unknown/release/kdspeak.wasm"
}
build relaxed +simd128,+relaxed-simd
build simd +simd128
build basic -simd128
ls -l web/*/*.wasm
