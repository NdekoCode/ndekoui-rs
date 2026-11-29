#!/usr/bin/env bash
# Builds both galleries with the `worst-case-generated` feature, for
# check.mjs:
# Leptos through Trunk to <out>/leptos, Dioxus through cargo and
# wasm-bindgen to <out>/dioxus, each without the wasm name section, which
# closes Playwright's devtools pipe. Run gen.mjs first.
# Usage: build-galleries.sh <out-dir>
set -u
OUT=$1
HERE=$(cd "$(dirname "$0")" && pwd)
REPO=$(cd "$HERE/../.." && pwd)
STRIP=/Users/ndekocode/Documents/Labs/Business/ndekoui/.local/rust/tools/lanes/strip_names.py
WRITE_INDEX=/Users/ndekocode/Documents/Labs/Business/ndekoui/.local/rust/tools/lanes/pytools/write_index.py
: "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR to your build folder}"
export CARGO_INCREMENTAL=0
export PATH="$HOME/.cache/ndekoui-rs-tools/bin:$HOME/.cargo/bin:$PATH"
mkdir -p "$OUT"

(cd "$REPO/gallery/leptos" && trunk build --offline --features worst-case-generated --dist "$OUT/leptos" > "$OUT/leptos-build.txt" 2>&1)
leptos_exit=$?
echo "leptos trunk exit $leptos_exit"
if [ "$leptos_exit" -ne 0 ]; then
  tail -20 "$OUT/leptos-build.txt"
  exit 1
fi
python3 -I "$STRIP" "$OUT/leptos" || exit 1

cd "$REPO" || exit 1
cargo build --offline -p gallery-dioxus --features worst-case-generated --target wasm32-unknown-unknown > "$OUT/dioxus-build.txt" 2>&1
dioxus_exit=$?
echo "dioxus cargo exit $dioxus_exit"
if [ "$dioxus_exit" -ne 0 ]; then
  tail -20 "$OUT/dioxus-build.txt"
  exit 1
fi
rm -rf "$OUT/dioxus"
mkdir -p "$OUT/dioxus"
wasm-bindgen --target web --no-typescript --out-dir "$OUT/dioxus" "$CARGO_TARGET_DIR/wasm32-unknown-unknown/debug/gallery-dioxus.wasm" || exit 1
(cd gallery/dioxus && tailwindcss -i tailwind.css -o "$OUT/dioxus/tailwind.css" > "$OUT/dioxus-tailwind.txt" 2>&1)
echo "dioxus tailwind exit $?"
python3 -I "$WRITE_INDEX" gallery/dioxus/index.html "$OUT/dioxus/index.html" || exit 1
cp gallery/dioxus/icon.svg "$OUT/dioxus/"
python3 -I "$STRIP" "$OUT/dioxus" || exit 1
ls -la "$OUT/leptos" "$OUT/dioxus" | awk 'NF > 5 {print $5, $9}'
