#!/bin/sh
# Runs GenTables.kt against all pinned detekt-cli jars (or specified version(s))
# to generate KtElement class hierarchy and KtVisitor/DetektVisitor delegation tables
# under tools/rulesrc/generated/<version>/.
#
# Usage:
#   tools/rulesrc/gen-tables.sh                  # all three versions
#   tools/rulesrc/gen-tables.sh 2.0.0-alpha.7    # one version
set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
. "$here/env.sh"
rulesrc_init_env

tool_jar="$root/target/rulesrc/gen-tables.jar"
mkdir -p "$(dirname "$tool_jar")"
if [ ! -f "$tool_jar" ] || [ "$here/GenTables.kt" -nt "$tool_jar" ]; then
  echo "gen-tables.sh: compiling GenTables.kt" >&2
  "$KOTLINC" "$here/GenTables.kt" -include-runtime -d "$tool_jar" >&2
fi

out_dir="$here/generated"

run_ver() {
  ver=$1
  jar=$(sh "$here/fetch.sh" "$ver")
  "$JAVA" -cp "$tool_jar" GenTables "$jar" "$ver" "$out_dir"
}

if [ $# -eq 0 ]; then
  run_ver 2.0.0-alpha.7
  run_ver 2.0.0-alpha.5
  run_ver 1.23.8
else
  for v in "$@"; do
    run_ver "$v"
  done
fi
