#!/bin/sh
# The real Android lint over a fixture directory, with a library classpath: the oracle for a lint
# check. Writes the fixture's expected.xml.
#
# usage: oracle.sh DIR ISSUES [CLASSPATH.txt] [lint options...]
#
#   DIR            the fixture, in the layout lint's command line reads (AndroidManifest.xml,
#                  res/, src/): lint runs inside it, because its report names the directory
#   ISSUES         the issues to check, comma-separated (lint's --check; it also turns on
#                  issues that are off by default)
#   CLASSPATH.txt  the jars the fixture's code compiles against besides android.jar and
#                  kotlin-stdlib, one per line (optional; "-" for none when options follow).
#                  A check of androidx's annotations needs androidx.annotation's jar here.
#   lint options   passed on (e.g. --config lint.xml)
#
# From the environment:
#   LINT           the lint command, of the version docs/PORTING-LINT.md names
#   ANDROID_HOME   the Android SDK
#   JAVA_HOME      a JDK
#   KOTLIN_STDLIB  kotlin-stdlib's jar: without it lint resolves no standard-library call and
#                  silently reports nothing for the checks that need one
#   COMPILE_SDK    the platform to compile against (default 35): platforms/android-$COMPILE_SDK
set -e
: "${LINT:?set LINT to the lint command}"
: "${ANDROID_HOME:?set ANDROID_HOME to the Android SDK}"
: "${JAVA_HOME:?set JAVA_HOME to a JDK}"
: "${KOTLIN_STDLIB:?set KOTLIN_STDLIB to the jar of kotlin-stdlib}"
[ $# -ge 2 ] || { echo "usage: oracle.sh DIR ISSUES [CLASSPATH.txt] [lint options...]" >&2; exit 2; }
dir=$(cd "$1" && pwd)
issues=$2
shift 2
sdk=${COMPILE_SDK:-35}
libraries="$ANDROID_HOME/platforms/android-$sdk/android.jar:$KOTLIN_STDLIB"
[ -f "$ANDROID_HOME/platforms/android-$sdk/android.jar" ] || { echo "no platforms/android-$sdk in $ANDROID_HOME" >&2; exit 1; }
rulejars=""
if [ $# -ge 1 ]; then
    if [ "$1" != "-" ]; then
        # lint 9.6's command line reads neither the classes nor the lint checks of an .aar on
        # --libraries (lint 8.9's did): pass an AAR's classes.jar there and its lint.jar on
        # --lint-rule-jars instead.
        aars=$(mktemp -d)
        trap 'rm -rf "$aars"' EXIT
        for lib in $(grep -v '^[[:space:]]*$' "$1"); do
            case $lib in
                *.aar)
                    x="$aars/$(basename "$lib" .aar)"
                    mkdir -p "$x"
                    (cd "$x" && unzip -oq "$lib" classes.jar lint.jar 2>/dev/null || true)
                    [ -f "$x/classes.jar" ] && libraries="$libraries:$x/classes.jar"
                    [ -f "$x/lint.jar" ] && rulejars="$rulejars:$x/lint.jar"
                    ;;
                *) libraries="$libraries:$lib" ;;
            esac
        done
        rulejars=${rulejars#:}
    fi
    shift
fi
[ -z "$rulejars" ] || set -- --lint-rule-jars "$rulejars" "$@"
export JAVA_HOME
cd "$dir"
rm -f expected.xml
# lint's exit status says whether it found errors, not whether it ran: the report does.
"$LINT" --quiet --sdk-home "$ANDROID_HOME" --compile-sdk-version "$sdk" --libraries "$libraries" \
    --check "$issues" --xml expected.xml "$@" "$dir" > expected.log 2>&1 || true
[ -f expected.xml ] || { echo "lint wrote no report: see $dir/expected.log" >&2; exit 1; }
rm -f expected.log
echo "$(grep -c '<issue$' expected.xml || true) findings in $dir/expected.xml"
