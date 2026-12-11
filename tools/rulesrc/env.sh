#!/bin/sh
# Shared JDK 21 and kotlinc discovery for tools/rulesrc/*.sh scripts.
# Source this file after setting `set -eu`.

rulesrc_init_env() {
  if [ -z "${JAVA_HOME:-}" ]; then
    _default_jdk="$HOME/.gradle/jdks/eclipse_adoptium-21-aarch64-os_x.2/jdk-21.0.6+7/Contents/Home"
    if [ -x "$_default_jdk/bin/java" ]; then
      JAVA_HOME=$_default_jdk
      export JAVA_HOME
    fi
  fi

  if [ -n "${JAVA_HOME:-}" ] && [ -x "$JAVA_HOME/bin/java" ]; then
    JAVA="$JAVA_HOME/bin/java"
    JAR_BIN="$JAVA_HOME/bin/jar"
  elif command -v java >/dev/null 2>&1; then
    JAVA=$(command -v java)
    JAR_BIN=$(command -v jar)
  else
    echo "rulesrc: no JDK found (set JAVA_HOME to a JDK 21 installation)" >&2
    exit 1
  fi

  if [ -z "${KOTLINC:-}" ]; then
    if command -v kotlinc >/dev/null 2>&1; then
      KOTLINC=$(command -v kotlinc)
    elif [ -x /opt/homebrew/bin/kotlinc ]; then
      KOTLINC=/opt/homebrew/bin/kotlinc
    else
      echo "rulesrc: kotlinc not found (set KOTLINC or install via brew install kotlin)" >&2
      exit 1
    fi
  fi

  export JAVA JAR_BIN KOTLINC
}

# Returns 0 if the jar shades com.intellij.* under org.jetbrains.kotlin.com.intellij.*.
rulesrc_jar_is_shaded() {
  "$JAR_BIN" tf "$1" | grep -q '^org/jetbrains/kotlin/com/intellij/psi/PsiElement\.class$'
}

# Returns 0 if the version string is detekt 1.x (e.g. 1.23.8).
rulesrc_is_detekt1() {
  case "$1" in
    1.*) return 0 ;;
    *) return 1 ;;
  esac
}
