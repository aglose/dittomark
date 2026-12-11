#!/bin/sh
# Write each tests/rulesrc/conformance/lang/<case>.out from the real Kotlin runtime:
#   kotlinc <case>.kt -include-runtime -d <case>.jar && java -jar <case>.jar > <case>.out
# Maintainers run it offline (JDK 21 and kotlinc as found by tools/rulesrc/env.sh); CI never runs
# a JVM. Outputs are committed and never edited by hand.
#
# Usage: tests/rulesrc/conformance/lang/gen.sh [case ...]   (default: every *.kt here)
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../../.." && pwd)
. "$root/tools/rulesrc/env.sh"
rulesrc_init_env
work=$(mktemp -d "${TMPDIR:-/tmp}/gl-lang-conf.XXXXXX")
trap 'rm -rf "$work"' EXIT
cd "$here"
if [ "$#" -eq 0 ]; then
  set -- $(ls *.kt | sed 's/\.kt$//')
fi
"$KOTLINC" -version 2>&1 | head -1 > "$work/version"
for c in "$@"; do
  "$KOTLINC" "$c.kt" -include-runtime -d "$work/$c.jar" 2>"$work/$c.err" || { cat "$work/$c.err" >&2; exit 1; }
  "$JAVA" -jar "$work/$c.jar" > "$c.out"
  echo "$c: $(wc -l < "$c.out" | tr -d ' ') lines"
done
echo "kotlinc: $(cat "$work/version")"
