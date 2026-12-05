#!/bin/bash
# Real ktlint 1.8.0, assembled from the Gradle cache (no download): see KtlintRun.java.
#   tools/ktlint/run.sh lint [--experimental] [--out FILE] PATH...
#   tools/ktlint/run.sh ast FILE...
#   tools/ktlint/run.sh rules
set -eu
cd "$(dirname "$0")/../.."
# A JDK 17 or later: $JAVA, else $JAVA_HOME/bin/java, else `java` on the PATH (javac beside it).
JAVA=${JAVA:-${JAVA_HOME:+$JAVA_HOME/bin/}java}
case $JAVA in */*) JAVAC=$(dirname "$JAVA")/javac ;; *) JAVAC=javac ;; esac
C=${GRADLE_CACHE:-$HOME/.gradle/caches/modules-2/files-2.1}
jar() { find "$C/$1/$2" -name '*.jar' ! -name '*-sources.jar' ! -name '*-javadoc.jar' | head -1; }
CP=""
for x in com.pinterest.ktlint/ktlint-rule-engine/1.8.0 com.pinterest.ktlint/ktlint-rule-engine-core/1.8.0 \
    com.pinterest.ktlint/ktlint-ruleset-standard/1.8.0 com.pinterest.ktlint/ktlint-cli-ruleset-core/1.8.0 \
    com.pinterest.ktlint/ktlint-logger/1.8.0 com.pinterest.ktlint/ktlint-cli-reporter-core/1.8.0 \
    com.pinterest.ktlint/ktlint-cli-reporter-checkstyle/1.8.0 org.jetbrains.kotlin/kotlin-compiler-embeddable/2.2.21 \
    org.jetbrains.kotlin/kotlin-stdlib/2.2.21 org.jetbrains.kotlin/kotlin-script-runtime/2.2.21 \
    org.jetbrains.kotlin/kotlin-daemon-embeddable/2.2.21 org.jetbrains.kotlinx/kotlinx-coroutines-core-jvm/1.8.0 \
    org.jetbrains/annotations/13.0 org.ec4j.core/ec4j-core/1.1.1 io.github.oshai/kotlin-logging-jvm/7.0.13 \
    org.slf4j/slf4j-api/2.0.18 dev.drewhamilton.poko/poko-annotations-jvm/0.20.1; do
  p=$(jar "${x%/*}" "${x##*/}")
  if [ -z "$p" ]; then echo "missing from the Gradle cache: $x" >&2; exit 1; fi
  CP="$CP:$p"
done
CP=${CP#:}
CLASSES=target/ktlintrun
mkdir -p "$CLASSES"
if [ tools/ktlint/KtlintRun.java -nt "$CLASSES/KtlintRun.class" ]; then
  "$JAVAC" -nowarn -cp "$CP" -d "$CLASSES" tools/ktlint/KtlintRun.java
fi
exec "$JAVA" -cp "$CP:$CLASSES" KtlintRun "$@"
