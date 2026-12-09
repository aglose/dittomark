#!/bin/sh
# Make `expected.xml` of a fixture here with the real detekt: one run per file set, each with its
# own configuration, and the runs' reports put together. This is what a project does with several
# detekt tasks, and what greenlight's single run must equal.
#
# usage: make-expected.sh FIXTURE_DIR [CLASSPATH.txt]
#
# Needs DETEKT_CLI (detekt-cli-2.0.0-alpha.7-all.jar) and JAVA_HOME (a JDK). The fixture holds a
# `runs.txt`: one run a line, `CONFIG.yml INPUT[:INPUT...]` (paths from the fixture's directory;
# an INPUT is a directory or a file). With a CLASSPATH.txt (jars, one per line, as
# tools/types/oracle.sh takes it) every run is a full analysis against those libraries, for the
# rules that need types.
set -e
: "${DETEKT_CLI:?set DETEKT_CLI to detekt-cli-2.0.0-alpha.7-all.jar}"
: "${JAVA_HOME:?set JAVA_HOME to a JDK}"
dir=$(cd "$1" && pwd)
full=""
if [ -n "$2" ]; then
    classpath=$(grep -v '^[[:space:]]*$' "$2" | grep -v '\.jmod$' | tr '\n' ':' | sed 's/:$//')
    full="--analysis-mode full --classpath $classpath --jdk-home $JAVA_HOME"
fi
cd "$dir"
tmp=$(mktemp -d)
n=0
while read -r config input; do
    [ -z "$config" ] && continue
    n=$((n + 1))
    "$JAVA_HOME/bin/java" -jar "$DETEKT_CLI" --input "$input" --config "$config" --base-path "$dir" $full \
        --report "checkstyle:$tmp/$n.xml" --fail-on-severity Never > "$tmp/$n.log" 2>&1 || { cat "$tmp/$n.log" >&2; exit 1; }
done < runs.txt
{
    echo '<?xml version="1.0" encoding="UTF-8"?>'
    echo '<checkstyle version="4.3">'
    for f in "$tmp"/*.xml; do
        grep -v '^<?xml\|^<checkstyle\|^</checkstyle' "$f"
    done
    echo '</checkstyle>'
} > expected.xml
echo "$(grep -c '<error' expected.xml) findings from $n runs in $dir/expected.xml"
rm -rf "$tmp"
