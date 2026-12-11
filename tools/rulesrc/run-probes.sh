#!/bin/sh
# Compiles and runs the WP02 probe rule sets through real detekt 2.0.0-alpha.7,
# 2.0.0-alpha.5, and 1.23.8, writing Checkstyle XML and baseline outputs under
# tests/fixtures/rulesrc/_probe/<version>/, and the configuration probe (WP04: severity,
# aliases, ignoreAnnotated, excludes, @Suppress by set, --all-rules) under
# tests/fixtures/rulesrc/_probe/<version>/config/.
#
# Usage:
#   tools/rulesrc/run-probes.sh                 # all three versions, both probes
#   tools/rulesrc/run-probes.sh 2.0.0-alpha.7   # single version
#   PROBES=config tools/rulesrc/run-probes.sh   # only the configuration probe (or PROBES=main)
set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
. "$here/env.sh"
rulesrc_init_env

probe_root="$here/probe"
out_root="$root/tests/fixtures/rulesrc/_probe"

run_probe_version() {
  ver=$1
  if rulesrc_is_detekt1 "$ver"; then
    rules_dir="$probe_root/detekt1"
    cfg="$probe_root/detekt1.yml"
  else
    rules_dir="$probe_root/detekt2"
    cfg="$probe_root/detekt2.yml"
  fi
  empty_cfg="$probe_root/empty.yml"
  out_dir="$out_root/$ver"
  mkdir -p "$out_dir"

  echo "=== Running probe suite for detekt $ver ===" >&2

  # 1. Main probe run (project config, without --build-upon-default-config) + baseline
  sh "$here/oracle.sh" \
    --version "$ver" \
    --rules "$rules_dir" \
    --src "$probe_root/src" \
    --config "$cfg" \
    --out-xml "$out_dir/expected.xml" \
    --out-baseline "$out_dir/baseline.xml" \
    "$probe_root"

  # 2. Same project config WITH --build-upon-default-config (tests bundled config.yml merging)
  sh "$here/oracle.sh" \
    --version "$ver" \
    --rules "$rules_dir" \
    --src "$probe_root/src" \
    --config "$cfg" \
    --out-xml "$out_dir/expected-build-upon-default.xml" \
    --no-baseline \
    --build-upon-default-config \
    "$probe_root"

  # 3. Empty project config WITHOUT --build-upon-default-config
  sh "$here/oracle.sh" \
    --version "$ver" \
    --rules "$rules_dir" \
    --src "$probe_root/src" \
    --config "$empty_cfg" \
    --out-xml "$out_dir/expected-empty.xml" \
    --no-baseline \
    "$probe_root"

  # 4. Empty project config WITH --build-upon-default-config
  sh "$here/oracle.sh" \
    --version "$ver" \
    --rules "$rules_dir" \
    --src "$probe_root/src" \
    --config "$empty_cfg" \
    --out-xml "$out_dir/expected-empty-build-upon-default.xml" \
    --no-baseline \
    --build-upon-default-config \
    "$probe_root"

  # 5. No configuration at all (detekt's default configuration, with the module's config.yml?)
  sh "$here/oracle.sh" \
    --version "$ver" \
    --rules "$rules_dir" \
    --src "$probe_root/src" \
    --no-config \
    --out-xml "$out_dir/expected-no-config.xml" \
    --no-baseline \
    "$probe_root"
}

run_config_probe_version() {
  ver=$1
  if rulesrc_is_detekt1 "$ver"; then
    rules_dir="$probe_root/config1"
    cfg="$probe_root/config1.yml"
  else
    rules_dir="$probe_root/config2"
    cfg="$probe_root/config2.yml"
  fi
  out_dir="$out_root/$ver/config"
  mkdir -p "$out_dir"

  echo "=== Running configuration probe for detekt $ver ===" >&2

  sh "$here/oracle.sh" \
    --version "$ver" \
    --rules "$rules_dir" \
    --src "$probe_root/config-src" \
    --config "$cfg" \
    --out-xml "$out_dir/expected.xml" \
    --out-baseline "$out_dir/baseline.xml" \
    "$probe_root"

  sh "$here/oracle.sh" \
    --version "$ver" \
    --rules "$rules_dir" \
    --src "$probe_root/config-src" \
    --config "$cfg" \
    --all-rules \
    --out-xml "$out_dir/expected-all-rules.xml" \
    --no-baseline \
    "$probe_root"
}

run_version() {
  case "${PROBES:-all}" in
    main) run_probe_version "$1" ;;
    config) run_config_probe_version "$1" ;;
    *) run_probe_version "$1"; run_config_probe_version "$1" ;;
  esac
}

if [ $# -eq 0 ]; then
  run_version 2.0.0-alpha.7
  run_version 2.0.0-alpha.5
  run_version 1.23.8
else
  for v in "$@"; do
    run_version "$v"
  done
fi
