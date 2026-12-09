#!/bin/bash
# The Kotlin compiler's tree for Kotlin files, in `greenlight dump`'s format, with greenlight's documented
# differences applied (see PsiDump.java): the evidence the parser corpus is checked against.
#   tools/psidump/run.sh FILE...                 print the trees
#   tools/psidump/run.sh --corpus                (re)write tests/parser/*.tree
#   tools/psidump/run.sh -out DIR -list LIST     write DIR/<path>.psi for each file in LIST
# The compiler is the one inside detekt's command-line jar (DETEKT_JAR), run by JAVA.
set -eu
cd "$(dirname "$0")/../.."
S=/private/tmp/claude-501/s/745839119948/scratchpad
JAVA=${JAVA:-/Users/aglose/.gradle/jdks/eclipse_adoptium-21-aarch64-os_x.2/jdk-21.0.6+7/Contents/Home/bin/java}
JAR=${DETEKT_JAR:-$S/tools/detekt-cli-2.0.0-alpha.7-all.jar}
CLASSES=target/psidump
mkdir -p "$CLASSES"
if [ tools/psidump/PsiDump.java -nt "$CLASSES/PsiDump.class" ]; then
  "$(dirname "$JAVA")/javac" -cp "$JAR" -d "$CLASSES" tools/psidump/PsiDump.java
fi
if [ "${1:-}" = --corpus ]; then
  for f in tests/parser/*.kt tests/parser/*.kts; do
    "$JAVA" -cp "$JAR:$CLASSES" PsiDump "$f" > "$f.tree"
  done
else
  "$JAVA" -cp "$JAR:$CLASSES" PsiDump "$@"
fi
