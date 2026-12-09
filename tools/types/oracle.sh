#!/bin/sh
# The real detekt, with full analysis, over a directory: the oracle for the rules that need types.
#
# usage: oracle.sh DIR CONFIG.yml CLASSPATH.txt OUT.xml [EXCLUDES]
#
#   DIR            what to analyse (a fixture directory, or a project)
#   CONFIG.yml     the detekt configuration (tools/types/mkconfig.py writes one)
#   CLASSPATH.txt  the jars the code compiles against, one per line (`greenlight model` writes it;
#                  for a fixture, a file naming kotlin-stdlib's jar is enough)
#   OUT.xml        where the checkstyle report goes
#   EXCLUDES       detekt's --excludes, e.g. '**/build/**,**/*.kts'
#
# Needs DETEKT_CLI (detekt-cli-<version>-all.jar, the version PORTING-TYPES.md names) and
# JAVA_HOME (a JDK, which is also the --jdk-home the code is analysed against).
set -e
: "${DETEKT_CLI:?set DETEKT_CLI to detekt-cli-<version>-all.jar}"
: "${JAVA_HOME:?set JAVA_HOME to a JDK}"
dir=$(cd "$1" && pwd)
classpath=$(grep -v '^[[:space:]]*$' "$3" | grep -v '\.jmod$' | tr '\n' ':' | sed 's/:$//')
rm -f "$4"
set -- "$dir" "$2" "$classpath" "$4" "${5:-}"
cd "$dir"
"$JAVA_HOME/bin/java" -Xmx10g -jar "$DETEKT_CLI" --input "$1" ${5:+--excludes "$5"} --config "$2" \
    --analysis-mode full --classpath "$3" --jdk-home "$JAVA_HOME" --base-path "$1" \
    --report "checkstyle:$4" --fail-on-severity Never --parallel > "$4.log" 2>&1 || { echo "detekt failed: see $4.log" >&2; exit 1; }
echo "$(grep -c '<error' "$4") findings in $4; $(grep -o 'There were [0-9]* compiler errors' "$4.log" || echo 'no compiler errors')"
