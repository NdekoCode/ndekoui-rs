#!/usr/bin/env bash
# Builds React's side of the worst-case pages from ndekoui's own files at a
# fixed commit: git archive reads them, esbuild bundles the pages of src/
# with them, and Tailwind compiles ndekoui's stylesheet over them, as the
# site's build does. The pages are the same as the galleries' worst-case
# pages, at /view/worst-case/<item>.
# Usage: build.sh <commit> <out-dir>
set -u
COMMIT=$1
OUT=$2
HERE=$(cd "$(dirname "$0")" && pwd)
NDEKOUI=/Users/ndekocode/Documents/Labs/Business/ndekoui
TOOLS=$HOME/.cache/ndekoui-rs-tools/bin
EXPORT=$(mktemp -d "${TMPDIR:-/tmp}/ndekoui-worst-case.XXXXXX")
git -C "$NDEKOUI" archive "$COMMIT" app/globals.css components hooks lib registry tsconfig.json | tar -x -C "$EXPORT" || exit 1
ln -s "$NDEKOUI/node_modules" "$EXPORT/node_modules"
cp -R "$HERE/src" "$EXPORT/worst-case"
# Without gen.mjs's pages, the harness still builds its own.
GENERATED="$EXPORT/worst-case/generated"
if [ ! -f "$GENERATED/pages.tsx" ]; then
  mkdir -p "$GENERATED"
  printf "import type { ComponentType } from 'react';\n\nexport const GENERATED_PAGES: Record<string, ComponentType> = {};\n" > "$GENERATED/pages.tsx"
fi
rm -rf "$OUT"
mkdir -p "$OUT"
"$TOOLS/esbuild" "$EXPORT/worst-case/main.tsx" --bundle --format=esm --jsx=automatic \
  --define:process.env.NODE_ENV='"production"' --outfile="$OUT/harness.js" --log-level=warning
esbuild_exit=$?
echo "esbuild exit $esbuild_exit"
(cd "$EXPORT" && "$TOOLS/tailwindcss" -i app/globals.css -o "$OUT/harness.css" > "$TMPDIR/worst-case-tailwind.out" 2>&1)
tailwind_exit=$?
tail -3 "$TMPDIR/worst-case-tailwind.out"
echo "tailwind exit $tailwind_exit"
cp "$HERE/index.html" "$OUT/index.html"
rm -rf "$EXPORT"
ls -la "$OUT" | awk 'NR > 1 {print $5, $9}'
