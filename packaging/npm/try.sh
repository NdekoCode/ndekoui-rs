#!/bin/sh
# Installs the packages that build.mjs made as a project would, then adds a
# component with the command they bring.
# Usage: packaging/npm/try.sh <folder made by build.mjs>
set -eu

root=$(cd "$(dirname "$0")/../.." && pwd)
packages=$(cd "$1" && pwd)
platform=$(node -p '`${process.platform}-${process.arch}`')
project=$(mktemp -d)

mkdir "$project/src"
cd "$project"
cp "$packages/ndekocode-ndekoui-$platform"-*.tgz platform.tgz
cp "$packages"/ndekoui-[0-9]*.tgz main.tgz
printf '[package]\nname = "try"\nversion = "0.1.0"\nedition = "2024"\n\n[dependencies]\nleptos = { version = "0.8", features = ["csr"] }\n' >Cargo.toml
printf 'fn main() {}\n' >src/main.rs
printf '@import "tailwindcss";\n' >input.css
# Without its own, npm installs into the first folder above that has one.
echo '{ "private": true }' >package.json

npm install --no-audit --no-fund ./platform.tgz ./main.tgz
npx --no-install ndekoui --version
for template in leptos leptos-ssr leptos-tauri dioxus gpui; do
  npx --no-install ndekoui init "new-$template" --template "$template" >/dev/null
  test -f "new-$template/src/main.rs"
done
cp -R "$root/dist/r" registry
npx --no-install ndekoui init --registry registry/rs --tailwind-input input.css
npx --no-install ndekoui add button --registry registry/rs --tailwind-input input.css
find src -name 'button*' | grep button
