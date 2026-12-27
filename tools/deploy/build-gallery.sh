#!/usr/bin/env bash
# Builds one gallery, optimised and cut into the parts its pages load one at a
# time, into a folder that `cargo xtask build-site` takes.
# Usage: build-gallery.sh <leptos|dioxus> <new folder>
# Needs on PATH: tailwindcss, wasm-bindgen and wasm-split-cli, at the versions
# that docs/ARCHITECTURE.md names.
set -euo pipefail

FRAMEWORK=$1
OUT=$2
TOOLS=$(cd "$(dirname "$0")" && pwd)
ROOT=$(cd "$TOOLS/../.." && pwd)
NAME=gallery-$FRAMEWORK

# The cut reads the link data and the names of the functions.
RUST_FLAGS="-Clink-args=--emit-relocs"

case $FRAMEWORK in
  leptos)
    STYLE_INPUT=style/main.css
    STYLE=main.css
    # Leptos gives each view its own type. Without erased types, compiling this
    # very large crate takes 28 GB of memory.
    RUST_FLAGS="$RUST_FLAGS --cfg erase_components"
    ;;
  dioxus)
    STYLE_INPUT=tailwind.css
    STYLE=tailwind.css
    ;;
  *)
    echo "No such gallery: $FRAMEWORK" >&2
    exit 2
    ;;
esac

mkdir "$OUT"
OUT=$(cd "$OUT" && pwd)

export CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS=$RUST_FLAGS
# Browsers accept a million functions in one program. The size setting melts
# small functions into others, which keeps the whole library under it.
export CARGO_PROFILE_RELEASE_OPT_LEVEL=s
# Many small units keep the compiler's memory low.
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=64
export CARGO_INCREMENTAL=0

cd "$ROOT/gallery/$FRAMEWORK"
cargo build --release --locked -p "$NAME" --target wasm32-unknown-unknown

BUILT=${CARGO_TARGET_DIR:-$ROOT/target}/wasm32-unknown-unknown/release
MAIN=$BUILT/$NAME-main.wasm
wasm-split-cli "$BUILT/$NAME.wasm" "$OUT" --target web --out-name "$NAME"
mv "$OUT/$NAME.wasm" "$MAIN"
wasm-bindgen --target web --no-typescript --keep-lld-exports --no-demangle --remove-name-section --out-name "$NAME" --out-dir "$OUT" "$MAIN"
rm "$MAIN"
python3 -I "$TOOLS/strip-sections.py" "$OUT"/*.wasm

tailwindcss -i "$STYLE_INPUT" -o "$OUT/$STYLE"
