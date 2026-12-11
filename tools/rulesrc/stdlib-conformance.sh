#!/bin/sh
# Run each tests/rulesrc/conformance/stdlib/<group>.kt ONCE with the real Kotlin runtime and write
# its output next to it as <group>.out (committed; never hand-edited). CI never runs this: the Rust
# test `rulesrc::stdlib::conformance` compares the table's rows with the committed outputs.
#
#   tools/rulesrc/stdlib-conformance.sh            # every group
#   tools/rulesrc/stdlib-conformance.sh strings    # one group
#
# Needs JDK 17 or 21 and `kotlinc` (see tools/rulesrc/env.sh).
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
# shellcheck source=env.sh
. "$here/env.sh"
rulesrc_init_env

dir="$root/tests/rulesrc/conformance/stdlib"
work=$(mktemp -d "${TMPDIR:-/tmp}/stdlib-conformance.XXXXXX")
trap 'rm -rf "$work"' EXIT

if [ "$#" -gt 0 ]; then
  groups="$*"
else
  groups=$(cd "$dir" && ls ./*.kt | sed 's|^\./||; s|\.kt$||')
fi

for g in $groups; do
  echo "== $g" >&2
  "$KOTLINC" "$dir/$g.kt" -include-runtime -d "$work/$g.jar" 2>"$work/$g.log" || { cat "$work/$g.log" >&2; exit 1; }
  "$JAVA" -Dfile.encoding=UTF-8 -jar "$work/$g.jar" >"$dir/$g.out"
  echo "   $(wc -l <"$dir/$g.out" | tr -d ' ') lines" >&2
done
