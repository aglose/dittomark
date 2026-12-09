#!/bin/sh
# What lint's own ApiLookup answers for an api-versions.xml (see ApiDump.java), for comparing
# greenlight's reader of the API database with it:
#
#   tools/lint/apidump.sh <sdk>/platforms/android-NN/data/api-versions.xml lint-api.txt
#   GREENLIGHT_TEST_API_XML=<the same xml> GREENLIGHT_TEST_API_DUMP=lint-api.txt \
#       cargo test --release api_database_agrees_with_lint -- --nocapture
#
# From the environment:
#   LINT_CLASSPATH  the jars lint runs from, ':'-separated (what its launch script puts on -cp)
#   JAVA_HOME       a JDK
set -e
: "${LINT_CLASSPATH:?set LINT_CLASSPATH to the jars lint runs from}"
: "${JAVA_HOME:?set JAVA_HOME to a JDK}"
[ $# -eq 2 ] || { echo "usage: apidump.sh API-VERSIONS.xml OUT.txt" >&2; exit 2; }
here=$(cd "$(dirname "$0")" && pwd)
classes=$(mktemp -d)
trap 'rm -rf "$classes"' EXIT
"$JAVA_HOME/bin/javac" -nowarn -cp "$LINT_CLASSPATH" -d "$classes" "$here/ApiDump.java"
# lint compiles the XML into its own cache directory; a scratch one, so nothing of the user's
# is touched.
"$JAVA_HOME/bin/java" -Xmx2g -DLINT_API_DATABASE="$1" -Duser.home="$classes" -cp "$LINT_CLASSPATH:$classes" ApiDump "$1" "$2"
echo "$(wc -l < "$2") answers in $2"
