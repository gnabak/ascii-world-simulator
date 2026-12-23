#!/usr/bin/env bash
# Builds the website into <out> (default: dist): the release wasm with its JS
# bindings, the styles and the static files. Needs the wasm32-unknown-unknown
# target, wasm-bindgen-cli at the version pinned in crates/ascii-web/Cargo.toml,
# and Node for Tailwind.
set -euo pipefail
out="$(mkdir -p "${1:-dist}" && cd "${1:-dist}" && pwd)"
web="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$web/../.." && pwd)"
target="${CARGO_TARGET_DIR:-$root/target}"
(cd "$root" && cargo build -p ascii-web --target wasm32-unknown-unknown --release)
rm -rf "$out"
mkdir -p "$out"
cp -r "$web/www/." "$out/"
wasm-bindgen --target web --no-typescript --remove-name-section --out-dir "$out/pkg" \
  "$target/wasm32-unknown-unknown/release/ascii_web.wasm"
cd "$web"
npm ci --silent --no-audit --no-fund
npx tailwindcss --input style/page.css --output "$out/style.css" --minify
