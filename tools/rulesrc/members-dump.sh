#!/bin/sh
# Compiles MembersDump.kt against a pinned detekt-cli jar (2.0.0-alpha.7, 2.0.0-alpha.5, or 1.23.8)
# and dumps PSI structure + Tier-1/Tier-2 member values in `members-v1` golden format.
#
# Usage:
#   tools/rulesrc/members-dump.sh [--version VER] FILE...
#   tools/rulesrc/members-dump.sh [--version VER] --out DIR [--skip-errors] FILE...
#   tools/rulesrc/members-dump.sh [--version VER] --corpus
#   tools/rulesrc/members-dump.sh --diff-versions FILE...
#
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
    --version|-v)
      version=$2
      shift 2
      ;;
    --corpus)
      mode="corpus"
      shift
      ;;
    --diff-versions)
      mode="diff"
      shift
      ;;
    *)
      break
      ;;
  esac
done

compile_for_version() {
  ver=$1
  jar=$(sh "$here/fetch.sh" "$ver")
  out_jar="$root/target/rulesrc/members-dump-$ver.jar"
  src_dir="$root/target/rulesrc/members-dump-src-$ver"
  src_file="$src_dir/MembersDump.kt"

  mkdir -p "$src_dir"
  if [ ! -f "$out_jar" ] || [ "$here/MembersDump.kt" -nt "$out_jar" ]; then
    if rulesrc_jar_is_shaded "$jar"; then
      sed 's/^import com\.intellij\./import org.jetbrains.kotlin.com.intellij./' \
        "$here/MembersDump.kt" > "$src_file"
    else
      cp "$here/MembersDump.kt" "$src_file"
    fi
    echo "members-dump.sh: compiling MembersDump.kt against detekt $ver" >&2
    "$KOTLINC" -Xskip-metadata-version-check -opt-in=org.jetbrains.kotlin.K1Deprecation -cp "$jar" "$src_file" -d "$out_jar" >&2
  fi
  echo "$jar:$out_jar"
}

run_for_version() {
  ver=$1
  shift
  cp_val=$(compile_for_version "$ver")
  "$JAVA" -cp "$cp_val" MembersDump "$@"
}

case "$mode" in
  corpus)
    out_dir="$root/tests/rulesrc/members"
    mkdir -p "$out_dir"
    rm -f "$out_dir"/*.members
    # Collect all `.kt` files in tests/parser/ (skipping `.kts` and files with parse errors).
    list_file="$root/target/rulesrc/parser-corpus.list"
    mkdir -p "$(dirname "$list_file")"
    find "$root/tests/parser" -maxdepth 1 -name '*.kt' | LC_ALL=C sort > "$list_file"
    run_for_version "$version" --out "$out_dir" --skip-errors --list "$list_file"
    count=$(find "$out_dir" -maxdepth 1 -name '*.members' | wc -l | tr -d ' ')
    size=$(du -sh "$out_dir" | awk '{print $1}')
    echo "members-dump.sh: wrote $count .members files ($size) in $out_dir using detekt $version" >&2
    ;;
  diff)
    if [ $# -eq 0 ]; then
      echo "usage: $0 --diff-versions FILE..." >&2
      exit 2
    fi
    for v in 2.0.0-alpha.7 2.0.0-alpha.5 1.23.8; do
      d="$root/target/rulesrc/members-diff-$v"
      rm -rf "$d"
      mkdir -p "$d"
      run_for_version "$v" --out "$d" --skip-errors "$@"
    done
    echo "=== diff 2.0.0-alpha.7 vs 2.0.0-alpha.5 ==="
    diff -ru "$root/target/rulesrc/members-diff-2.0.0-alpha.7" "$root/target/rulesrc/members-diff-2.0.0-alpha.5" || true
    echo "=== diff 2.0.0-alpha.7 vs 1.23.8 ==="
    diff -ru "$root/target/rulesrc/members-diff-2.0.0-alpha.7" "$root/target/rulesrc/members-diff-1.23.8" || true
    ;;
  files)
    run_for_version "$version" "$@"
    ;;
esac
