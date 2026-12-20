#!/usr/bin/env bash
# Builds the website into <out> (default: dist): the release wasm, its JS
# bindings and the static files. Needs the wasm32-unknown-unknown target and
# wasm-bindgen-cli at the version pinned in crates/ascii-web/Cargo.toml.
set -euo pipefail
out="${1:-dist}"
root="$(cd "$(dirname "$0")/../.." && pwd)"
target="${CARGO_TARGET_DIR:-$root/target}"
cargo build -p ascii-web --target wasm32-unknown-unknown --release
rm -rf "$out"
mkdir -p "$out"
cp -r "$root/crates/ascii-web/www/." "$out/"
wasm-bindgen --target web --no-typescript --out-dir "$out/pkg" \
  "$target/wasm32-unknown-unknown/release/ascii_web.wasm"
