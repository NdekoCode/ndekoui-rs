#!/bin/sh
# Writes the mod.rs of the hand-written folders of registry/gpui.
set -eu
cd "$(dirname "$0")/../../registry/gpui"
for folder in ui core hooks lib; do
  ls "$folder" | grep -vx mod.rs | sed 's/\.rs$//' | sort | sed 's/.*/pub mod &;/' > "$folder/mod.rs"
done
