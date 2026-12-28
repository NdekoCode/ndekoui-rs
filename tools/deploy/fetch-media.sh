#!/usr/bin/env bash
# Adds to a built site the sample photos and clips that media.sha256 lists. Their
# licence does not clearly cover handing the files out, so the repository does
# not hold them: they are copied from the site that is online.
# Usage: fetch-media.sh <built site>
set -euo pipefail

SITE=$(cd "$1" && pwd)
LIST=$(cd "$(dirname "$0")" && pwd)/media.sha256
HOST=https://rs.ndekocode.dev

copy_file() {
  curl --fail --silent --show-error --create-dirs --max-time 60 --retry 4 --retry-all-errors --output "$SITE/$1" "$HOST/$1"
}
export -f copy_file
export SITE HOST

cut -d ' ' -f 3- "$LIST" | xargs -n 1 -P 8 bash -c 'copy_file "$0"'
(cd "$SITE" && shasum --algorithm 256 --check --quiet "$LIST")

COUNT=$(wc -l < "$LIST")
echo "$COUNT sample media files added"
