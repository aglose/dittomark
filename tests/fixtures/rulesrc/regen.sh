#!/bin/sh
# Make the goldens of the end-to-end cases here with the real detekt (`tools/rulesrc/oracle.sh`).
# Maintainers only (needs the jars, a JDK and kotlinc: see tools/rulesrc/README.md); CI never runs
# this, `tests/rulesrc.rs` compares greenlight with what it wrote.
#
# usage: tests/fixtures/rulesrc/regen.sh CASE...        (a directory name here, or a path)
#
# A case is a directory with (every key optional, `case.txt` itself may be absent):
#
#   rules/         the rule module (Gradle layout or a flat directory of .kt files)
#   src/           what detekt analyses
#   detekt.yml     the configuration
#   case.txt       `key = value` lines:
#                    version = 2.0.0-alpha.7 | 2.0.0-alpha.5 | 1.23.8    (default 2.0.0-alpha.7)
#                    also    = 2.0.0-alpha.5          another version to make `expected-VERSION.xml`
#                                                     and `baseline-VERSION.xml` for (repeatable)
#                    rules   = rules                  the rule module, relative to the case
#                    helpers = shared                 helper modules the rule module depends on (the
#                                                     case's build scripts say so): compiled with it,
#                                                     as one jar, as Gradle's classpath would
#                    src     = src                    the input, relative to the case
#                    config  = detekt.yml             the configuration, relative to the case
#                    flags   = --build-upon-default-config   extra oracle.sh flags
#                    run     = CONFIG INPUT           one detekt run per line, the reports put
#                                                     together (`[[detekt.sets]]`); with runs there
#                                                     is no baseline.xml
#
# Writes `expected.xml` and `baseline.xml` (and `expected-VERSION.xml`, `baseline-VERSION.xml` for
# each `also`).
set -eu

here=$(cd "$(dirname "$0")" && pwd)
oracle="$here/../../../tools/rulesrc/oracle.sh"

key() { # key DEFAULT: the last `key = value` of case.txt
    v=$(sed -n "s/^$1[[:space:]]*=[[:space:]]*//p" "$case_dir/case.txt" 2>/dev/null | tail -n 1)
    if [ -n "$v" ]; then echo "$v"; else echo "$2"; fi
}
keys() {
    sed -n "s/^$1[[:space:]]*=[[:space:]]*//p" "$case_dir/case.txt" 2>/dev/null || true
}

for arg in "$@"; do
    case "$arg" in
        /*|./*|../*) case_dir=$(cd "$arg" && pwd) ;;
        *) case_dir="$here/$arg" ;;
    esac
    version=$(key version 2.0.0-alpha.7)
    rules=$(key rules rules)
    src=$(key src src)
    config=$(key config detekt.yml)
    flags=$(key flags "")
    rules_dir="$case_dir/$rules"
    merged=""
    helpers=$(key helpers "")
    if [ -n "$helpers" ]; then
        # The module and its helpers' Kotlin sources and resources in one module directory.
        merged=$(mktemp -d)
        cp -R "$case_dir/$rules/." "$merged/"
        for h in $helpers; do
            mkdir -p "$merged/src/main/kotlin"
            if [ -d "$case_dir/$h/src/main/kotlin" ]; then
                cp -R "$case_dir/$h/src/main/kotlin/." "$merged/src/main/kotlin/"
            else
                cp -R "$case_dir/$h/." "$merged/src/main/kotlin/"
            fi
        done
        rules_dir="$merged"
    fi
    versions="$version"
    for a in $(keys also); do versions="$versions $a"; done
    for v in $versions; do
        if [ "$v" = "$version" ]; then suffix=""; else suffix="-$v"; fi
        out="$case_dir/expected$suffix.xml"
        base="$case_dir/baseline$suffix.xml"
        if keys run | grep -q .; then
            tmp=$(mktemp -d)
            n=0
            keys run | while read -r cfg input; do
                n=$((n + 1))
                # shellcheck disable=SC2086
                sh "$oracle" --version "$v" --rules "$rules_dir" --src "$case_dir/$input" --config "$case_dir/$cfg" \
                    --out-xml "$tmp/$n.xml" --no-baseline $flags "$case_dir"
            done
            {
                echo '<?xml version="1.0" encoding="UTF-8"?>'
                echo '<checkstyle version="4.3">'
                for f in "$tmp"/*.xml; do
                    grep -v '^<?xml\|^<checkstyle\|^</checkstyle' "$f"
                done
                echo '</checkstyle>'
            } > "$out"
            rm -rf "$tmp"
        else
            # shellcheck disable=SC2086
            sh "$oracle" --version "$v" --rules "$rules_dir" --src "$case_dir/$src" --config "$case_dir/$config" \
                --out-xml "$out" --out-baseline "$base" $flags "$case_dir"
        fi
    done
    [ -z "$merged" ] || rm -rf "$merged"
done
