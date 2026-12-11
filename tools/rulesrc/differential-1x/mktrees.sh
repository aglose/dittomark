#!/bin/sh
# Copies the Kotlin (.kt, .kts) of real source trees into $GL_DIFF_WORK/trees/NAME, the input of the
# 1.x differential run (no build outputs: greenlight skips /build/ by default and detekt would not).
#
# Usage:
#   tools/rulesrc/differential-1x/mktrees.sh NAME=DIR [NAME=DIR ...]
#   e.g. mktrees.sh ex=~/scratch/element-x-android corpus=~/scratch/detekt-custom-corpus gltests=tests
#
# Element X, the custom-rule corpus, this repository's tests and the detekt 1.x fixtures were the
# trees of the recorded run; any other local Kotlin trees add coverage.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../.." && pwd)
work=${GL_DIFF_WORK:-$root/target/differential-1x}
mkdir -p "$work/trees"
for pair in "$@"; do
  name=${pair%%=*}
  dir=${pair#*=}
  mkdir -p "$work/trees/$name"
  rsync -a --prune-empty-dirs --include='*/' --include='*.kt' --include='*.kts' --exclude='*' \
    --exclude='build/' --exclude='.git/' --exclude='.gradle/' "$dir/" "$work/trees/$name/"
done
for d in "$work"/trees/*; do
  echo "$(basename "$d") $(find "$d" -type f | wc -l)"
done
