#!/bin/sh
# The real compiler's PSI and visitor walk of Kotlin files (`walk-v1`, PsiWalk.kt), the oracle of
# the PSI view's element types, classes, ranges and walker (tests/rulesrc_psi.rs).
#
# Usage:
#   tools/rulesrc/psi-walk.sh [--version VER] FILE...              # to stdout
#   tools/rulesrc/psi-walk.sh [--version VER] --out DIR FILE...    # DIR/<stem>.walk
#   tools/rulesrc/psi-walk.sh --fixtures                           # every tests/fixtures/rulesrc/walk case,
#                                                                  # 2.0.0-alpha.7 and 1.23.8
# Default version: 2.0.0-alpha.7
set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
. "$here/env.sh"
rulesrc_init_env

version="2.0.0-alpha.7"
mode="files"
while [ $# -gt 0 ]; do
  case "$1" in
    --version|-v) version=$2; shift 2 ;;
    --fixtures) mode="fixtures"; shift ;;
    *) break ;;
  esac
done

compile_for_version() {
  ver=$1
  jar=$(sh "$here/fetch.sh" "$ver")
  out_jar="$root/target/rulesrc/psi-walk-$ver.jar"
  src_dir="$root/target/rulesrc/psi-walk-src-$ver"
  mkdir -p "$src_dir"
  if [ ! -f "$out_jar" ] || [ "$here/PsiWalk.kt" -nt "$out_jar" ] || [ "$here/gen-walk-visitor.py" -nt "$out_jar" ]; then
    shaded=0
    if rulesrc_jar_is_shaded "$jar"; then
      shaded=1
      sed 's/^import com\.intellij\./import org.jetbrains.kotlin.com.intellij./' "$here/PsiWalk.kt" > "$src_dir/PsiWalk.kt"
    else
      cp "$here/PsiWalk.kt" "$src_dir/PsiWalk.kt"
    fi
    python3 -I "$here/gen-walk-visitor.py" "$ver" "$shaded" "$src_dir/WalkVisitor.kt"
    echo "psi-walk.sh: compiling PsiWalk.kt against detekt $ver" >&2
    "$KOTLINC" -Xskip-metadata-version-check -nowarn -opt-in=org.jetbrains.kotlin.K1Deprecation -opt-in=org.jetbrains.kotlin.psi.KtExperimentalApi -cp "$jar" "$src_dir/PsiWalk.kt" "$src_dir/WalkVisitor.kt" -d "$out_jar" >&2
  fi
  echo "$jar:$out_jar"
}

run_for_version() {
  ver=$1
  shift
  cp_val=$(compile_for_version "$ver")
  "$JAVA" -cp "$cp_val" PsiWalk "$@"
}

case "$mode" in
  fixtures)
    # Each case directory holds one source, named after the directory: one run per version.
    list="$root/target/rulesrc/psi-walk-fixtures.list"
    mkdir -p "$(dirname "$list")"
    find "$root/tests/fixtures/rulesrc/walk" -mindepth 2 -maxdepth 2 \( -name '*.kt' -o -name '*.kts' \) | LC_ALL=C sort > "$list"
    for ver in 2.0.0-alpha.7 1.23.8; do
      tmp="$root/target/rulesrc/psi-walk-out-$ver"
      rm -rf "$tmp"
      # shellcheck disable=SC2046
      run_for_version "$ver" --out "$tmp" $(cat "$list")
      while read -r src; do
        dir=$(dirname "$src")
        stem=$(basename "$dir")
        suffix=""
        [ "$ver" = "1.23.8" ] && suffix="-1.23.8"
        mv "$tmp/$stem.walk" "$dir/$stem.walk$suffix"
      done < "$list"
    done
    ;;
  files)
    run_for_version "$version" "$@"
    ;;
esac
