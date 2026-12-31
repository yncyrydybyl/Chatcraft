#!/usr/bin/env bash
# Build the inventory widget for Element into one folder of static files.
#
#   scripts/build-widget.sh [folder]        default: target/widget
#
# Needs: rustup target add wasm32-unknown-unknown
#        cargo install wasm-bindgen-cli     (the version in Cargo.lock)
set -euo pipefail
cd "$(dirname "$0")/.."
out="${1:-target/widget}"
export CARGO_PROFILE_RELEASE_OPT_LEVEL=s
cargo build --release --target wasm32-unknown-unknown -p chatcraft --bin chatcraft
mkdir -p "$out"
"${WASM_BINDGEN:-wasm-bindgen}" --target web --no-typescript --out-name chatcraft --out-dir "$out" \
  "${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release/chatcraft.wasm"
cp crates/chatcraft-widget/widget.html "$out/index.html"
cp crates/chatcraft-widget/widget.js "$out/"
du -sh "$out"
