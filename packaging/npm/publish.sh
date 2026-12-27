#!/bin/sh
# Publishes the packages that build.mjs made: the platforms first and the main
# one last, so that it never names a version npm does not have. A version that
# is already there is skipped, so a release that stopped halfway can run again.
# Usage: packaging/npm/publish.sh <folder made by build.mjs> [npm publish options]
set -eu

folder=$1
shift

for package in "$folder"/ndekocode-ndekoui-*.tgz "$folder"/ndekoui-[0-9]*.tgz; do
  spec=$(tar -xOzf "$package" package/package.json | node -p 'const { name, version } = JSON.parse(require("fs").readFileSync(0)); `${name}@${version}`')
  if npm view "$spec" version >/dev/null 2>&1; then
    echo "$spec is already published"
    continue
  fi
  npm publish "$package" --access public "$@"
done
