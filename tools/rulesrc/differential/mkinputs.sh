#!/bin/sh
# Scratch copies of Kotlin trees (only .kt / .kts) used as the differential inputs.
set -eu
D=${GL_DIFF_DIR:-$PWD/diff2}
WT=${GL_REPO:-$PWD}
mkdir -p "$D/inputs"
cd "$D/inputs"
cp_kt() {
  mkdir -p "$2"
  rsync -a --prune-empty-dirs --exclude='.git/' --exclude='build/' --exclude='.gradle/' --exclude='node_modules/' \
    --include='*/' --include='*.kt' --include='*.kts' --exclude='*' "$1/" "$2/"
}
cp_kt "$HOME/scratch/element-x-android" elementx
cp_kt "$WT/tests/fixtures" fixtures
for p in AndroidStudioProjects/HomeSafe AndroidStudioProjects/alkaa-main AndroidStudioProjects/HappyApp AndroidStudioProjects/workoutApp AndroidStudioProjects/GoogleSignIn scratch/detekt-custom-corpus; do
  cp_kt "$HOME/$p" "local/$(basename "$p")"
done
for d in elementx fixtures local; do
  echo "$d $(find $d -name '*.kt' | wc -l) kt $(find $d -name '*.kts' | wc -l) kts"
done
