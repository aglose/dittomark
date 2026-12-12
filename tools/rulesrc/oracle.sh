#!/bin/sh
# Compiles a custom detekt rule module from Kotlin source against a pinned detekt-cli jar,
# runs real detekt CLI on its target sources + detekt.yml, and writes expected.xml & baseline.xml.
#
# Usage:
#   tools/rulesrc/oracle.sh [OPTIONS] <fixture-dir>
#
# Options:
#   --version VER                detekt version: 2.0.0-alpha.7 (default), 2.0.0-alpha.5, 1.23.8
#   --rules DIR                  rule module directory (default: <fixture-dir>/rules)
#   --src DIR                    Kotlin input directory to analyze (default: <fixture-dir>/src)
#   --config FILE                detekt YAML config (default: <fixture-dir>/detekt.yml)
#   --out-xml FILE               checkstyle XML output path (default: <fixture-dir>/expected.xml)
#   --out-baseline FILE          baseline XML output path (default: <fixture-dir>/baseline.xml)
#   --no-baseline                skip generating baseline.xml
#   --build-upon-default-config  pass --build-upon-default-config to detekt
#   --all-rules                  pass --all-rules to detekt
#   --no-config                  run detekt with no --config at all (only its default configuration)
#   --plugin-jar FILE            skip compiling --rules and use this prebuilt plugin jar
#   --analysis-mode full|light   2.x only. `full` runs the rules that need type resolution
#                                (RequiresAnalysisApi) with a classpath; default light, as detekt does
#   --classpath-file FILE        full mode: one jar path per line (the format of tools/types/oracle.sh;
#                                `.jmod` lines are dropped). Default: the list `tools/ci/classpath.sh`
#                                prints (kotlin-stdlib, kotlinx-coroutines, java.base.jmod).
#   --no-classpath               full mode with no --classpath at all (the "no classpath entries" case)
#   --jdk-home DIR               full mode: detekt's --jdk-home (default $JAVA_HOME)
#   --allow-compiler-errors      do not fail when detekt's log reports compiler errors in full mode
set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
. "$here/env.sh"
rulesrc_init_env

version="2.0.0-alpha.7"
rules_dir=""
src_dir=""
config_file=""
out_xml=""
out_baseline=""
want_baseline=1
build_upon_default=0
all_rules=0
no_config=0
prebuilt_plugin=""
fixture_dir=""
analysis_mode=""
classpath_file=""
no_classpath=0
jdk_home=""
allow_compiler_errors=0

while [ $# -gt 0 ]; do
  case "$1" in
    --version|-v) version=$2; shift 2 ;;
    --rules) rules_dir=$2; shift 2 ;;
    --src) src_dir=$2; shift 2 ;;
    --config) config_file=$2; shift 2 ;;
    --out-xml) out_xml=$2; shift 2 ;;
    --out-baseline) out_baseline=$2; shift 2 ;;
    --no-baseline) want_baseline=0; shift ;;
    --build-upon-default-config) build_upon_default=1; shift ;;
    --all-rules) all_rules=1; shift ;;
    --no-config) no_config=1; shift ;;
    --plugin-jar) prebuilt_plugin=$2; shift 2 ;;
    --analysis-mode) analysis_mode=$2; shift 2 ;;
    --classpath-file) classpath_file=$2; shift 2 ;;
    --no-classpath) no_classpath=1; shift ;;
    --jdk-home) jdk_home=$2; shift 2 ;;
    --allow-compiler-errors) allow_compiler_errors=1; shift ;;
    --help|-h)
      sed -n '2,30p' "$0" >&2
      exit 0
      ;;
    -*)
      echo "oracle.sh: unknown option: $1" >&2
      exit 2
      ;;
    *)
      fixture_dir=$1
      shift
      ;;
  esac
done

abs_path() {
  p=$1
  case "$p" in
    /*) echo "$p" ;;
    *) echo "$(pwd)/$p" ;;
  esac
}

if [ -n "$fixture_dir" ]; then
  fixture_dir=$(cd "$fixture_dir" && pwd)
  [ -n "$rules_dir" ] || rules_dir="$fixture_dir/rules"
  [ -n "$src_dir" ] || src_dir="$fixture_dir/src"
  [ -n "$config_file" ] || config_file="$fixture_dir/detekt.yml"
  [ -n "$out_xml" ] || out_xml="$fixture_dir/expected.xml"
  [ -n "$out_baseline" ] || out_baseline="$fixture_dir/baseline.xml"
else
  if [ -z "$src_dir" ] || { [ -z "$config_file" ] && [ "$no_config" -eq 0 ]; } || [ -z "$out_xml" ]; then
    echo "oracle.sh: provide <fixture-dir> or all of --src, --config (or --no-config), --out-xml" >&2
    exit 2
  fi
  fixture_dir=$(cd "$(dirname "$src_dir")" && pwd)
fi

src_dir=$(cd "$src_dir" && pwd)
[ "$no_config" -eq 1 ] || config_file=$(abs_path "$config_file")
out_xml=$(abs_path "$out_xml")
if [ "$want_baseline" -eq 1 ]; then
  [ -n "$out_baseline" ] || out_baseline="$(dirname "$out_xml")/baseline.xml"
  out_baseline=$(abs_path "$out_baseline")
fi

detekt_jar=$(sh "$here/fetch.sh" "$version")

case "$analysis_mode" in
  ""|light) analysis_mode="" ;;
  full)
    if rulesrc_is_detekt1 "$version"; then
      echo "oracle.sh: --analysis-mode full is for 2.x only" >&2
      exit 2
    fi
    ;;
  *) echo "oracle.sh: --analysis-mode takes full or light" >&2; exit 2 ;;
esac

work_dir=$(mktemp -d "${TMPDIR:-/tmp}/greenlight-rulesrc-oracle.XXXXXX")
trap 'rm -rf "$work_dir"' EXIT

if [ -n "$prebuilt_plugin" ]; then
  plugin_jar=$(abs_path "$prebuilt_plugin")
else
  [ -n "$rules_dir" ] || { echo "oracle.sh: missing --rules or --plugin-jar" >&2; exit 2; }
  rules_dir=$(cd "$rules_dir" && pwd)

  classes_dir="$work_dir/classes"
  mkdir -p "$classes_dir"

  # Locate Kotlin source root(s): standard Gradle layout or flat directory.
  kt_list="$work_dir/sources.list"
  if [ -d "$rules_dir/src/main/kotlin" ] || [ -d "$rules_dir/src/main/java" ]; then
    for d in "$rules_dir/src/main/kotlin" "$rules_dir/src/main/java"; do
      [ -d "$d" ] && find "$d" -name '*.kt'
    done | LC_ALL=C sort > "$kt_list"
  else
    find "$rules_dir" -name '*.kt' | LC_ALL=C sort > "$kt_list"
  fi

  if [ ! -s "$kt_list" ]; then
    echo "oracle.sh: no .kt rule sources found under $rules_dir" >&2
    exit 1
  fi

  echo "oracle.sh: compiling rule module ($rules_dir) against detekt $version" >&2
  # Pass source file list via @argfile for kotlinc.
  "$KOTLINC" -jvm-target 17 -Xskip-metadata-version-check -cp "$detekt_jar" -d "$classes_dir" "@$kt_list" >&2

  # Copy module resources (META-INF/services/*, config/config.yml, etc.).
  if [ -d "$rules_dir/src/main/resources" ]; then
    cp -R "$rules_dir/src/main/resources/." "$classes_dir/"
  elif [ -d "$rules_dir/resources" ]; then
    cp -R "$rules_dir/resources/." "$classes_dir/"
  elif [ -d "$rules_dir/META-INF" ]; then
    cp -R "$rules_dir/META-INF" "$classes_dir/"
    [ -d "$rules_dir/config" ] && cp -R "$rules_dir/config" "$classes_dir/"
  fi

  plugin_jar="$work_dir/rules-plugin.jar"
  "$JAR_BIN" cf "$plugin_jar" -C "$classes_dir" .
fi

if rulesrc_is_detekt1 "$version"; then
  report_id="xml"
else
  report_id="checkstyle"
fi

mkdir -p "$(dirname "$out_xml")"
rm -f "$out_xml"

run_detekt() {
  log_file="$work_dir/detekt.log"
  rc=0
  "$JAVA" -jar "$detekt_jar" "$@" > "$log_file" 2>&1 || rc=$?
  if [ "$rc" -ne 0 ] && [ "$rc" -ne 2 ]; then
    echo "oracle.sh: detekt $version failed (exit $rc):" >&2
    cat "$log_file" >&2
    exit "$rc"
  fi
  if [ -n "$analysis_mode" ] && [ "$allow_compiler_errors" -eq 0 ] && grep -q 'compiler errors' "$log_file"; then
    echo "oracle.sh: detekt $version reported compiler errors in full mode (--allow-compiler-errors to accept):" >&2
    cat "$log_file" >&2
    exit 1
  fi
  if [ -n "${ORACLE_KEEP_LOG:-}" ]; then
    cp "$log_file" "$ORACLE_KEEP_LOG"
  fi
}

# Options common to both runs: the plugin, the configuration as asked, the input.
set -- --plugins "$plugin_jar" --disable-default-rulesets
if [ -n "$analysis_mode" ]; then
  # Full analysis, as tools/types/oracle.sh runs it: --analysis-mode full --classpath --jdk-home
  # (no --jvm-target: the typed fixtures were recorded with the default).
  [ -n "$jdk_home" ] || jdk_home=${JAVA_HOME:?oracle.sh: full mode needs --jdk-home or JAVA_HOME}
  set -- "$@" --analysis-mode full --jdk-home "$jdk_home"
  if [ "$no_classpath" -eq 0 ]; then
    if [ -z "$classpath_file" ]; then
      classpath_file=$(sh "$root/tools/ci/classpath.sh" | tail -n 1)
    fi
    classpath=$(grep -v '^[[:space:]]*$' "$classpath_file" | grep -v '\.jmod$' | tr '\n' ':' | sed 's/:$//')
    set -- "$@" --classpath "$classpath"
  fi
fi
[ "$build_upon_default" -eq 0 ] || set -- "$@" --build-upon-default-config
[ "$all_rules" -eq 0 ] || set -- "$@" --all-rules
[ "$no_config" -eq 1 ] || set -- "$@" --config "$config_file"
set -- "$@" --input "$src_dir" --base-path "$fixture_dir"

echo "oracle.sh: running detekt $version -> $out_xml" >&2
run_detekt "$@" --report "$report_id:$out_xml"

if [ ! -f "$out_xml" ]; then
  echo "oracle.sh: detekt did not produce $out_xml; log:" >&2
  cat "$work_dir/detekt.log" >&2
  exit 1
fi

findings=$(grep -c '<error ' "$out_xml" || true)
echo "oracle.sh: wrote $out_xml ($findings findings)" >&2

if [ "$want_baseline" -eq 1 ]; then
  mkdir -p "$(dirname "$out_baseline")"
  rm -f "$out_baseline"
  echo "oracle.sh: creating baseline -> $out_baseline" >&2
  run_detekt "$@" --create-baseline --baseline "$out_baseline"
  if [ ! -f "$out_baseline" ]; then
    echo "oracle.sh: detekt did not produce $out_baseline; log:" >&2
    cat "$work_dir/detekt.log" >&2
    exit 1
  fi
  entries=$(grep -c '<ID>' "$out_baseline" || true)
  echo "oracle.sh: wrote $out_baseline ($entries baseline entries)" >&2
fi
