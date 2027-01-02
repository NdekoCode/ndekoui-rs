#!/usr/bin/env bash
# Builds the pages that GPUI draws itself, into a folder that `cargo xtask build-site` takes.
# Usage: build-gpui.sh <new folder>
# Needs on PATH: wasm-bindgen, at the version of gpui/Cargo.lock.
set -euo pipefail

OUT=$1
ROOT=$(cd "$(dirname "$0")/../.." && pwd)

mkdir "$OUT"
OUT=$(cd "$OUT" && pwd)

cd "$ROOT/gpui"
python3 -I tools/catalogue.py
PROGRAMS=()
for file in gallery/src/bin/pages_*.rs; do
  PROGRAMS+=("$(basename "$file" .rs)")
done
cargo build --profile web --locked -p ndekoui-gpui-gallery --target wasm32-unknown-unknown "${PROGRAMS[@]/#/--bin=}"

BUILT=${CARGO_TARGET_DIR:-$ROOT/gpui/target}/wasm32-unknown-unknown/web
for program in "${PROGRAMS[@]}"; do
  wasm-bindgen --target web --no-typescript --no-demangle --remove-name-section --out-dir "$OUT" "$BUILT/$program.wasm"
done
cp gallery/pages.json "$OUT/pages.json"
