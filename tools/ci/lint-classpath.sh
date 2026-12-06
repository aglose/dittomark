#!/bin/sh
# Writes the classpath list `tests/lint_types.rs` needs (DITTOMARK_TEST_LINT_CLASSPATH):
# Android SDK platform 35's android.jar (with data/ beside it), kotlin-stdlib-2.4.21.jar and
# kotlinx-coroutines-core-jvm-1.9.0.jar (from classpath.sh), and the checksummed annotation jars
# and Compose runtime libraries listed in lint-classpath.sha256 (an .aar is read as its
# classes.jar).
#
#   tools/ci/lint-classpath.sh [-o LISTFILE]   prints the list file's path on its last line
set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
dir=${DITTOMARK_CI_JARS:-$root/target/ci-libs}
sums=${DITTOMARK_CI_LINT_SUMS:-$here/lint-classpath.sha256}
sdk=${COMPILE_SDK:-35}
list=$dir/lint-classpath.txt
while getopts o: opt; do
  case $opt in
    o) list=$OPTARG ;;
    *) echo "usage: $0 [-o LISTFILE]" >&2; exit 2 ;;
  esac
done

say() { echo "lint-classpath.sh: $*" >&2; }
die() { say "$*"; exit 1; }

sha256_of() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | cut -d' ' -f1
  else shasum -a 256 "$1" | cut -d' ' -f1; fi
}

wanted() {
  w=$(awk -v f="$1" '$2 == f { print $1 }' "$sums")
  [ -n "$w" ] || die "no checksum for $1 in $sums"
  echo "$w"
}

fetch() {
  repo=$1
  group=$2
  artifact=$3
  version=$4
  file=$artifact-$version.${5:-jar}
  want=$(wanted "$file")
  path=$dir/$file
  if [ -f "$path" ] && [ "$(sha256_of "$path")" = "$want" ]; then
    say "$file: present, checksum ok"
    return
  fi
  rm -f "$path"
  url=$repo/$(echo "$group" | tr . /)/$artifact/$version/$file
  say "$file: fetching $url"
  mkdir -p "$dir"
  tmp=$path.part.$$
  curl --fail --silent --show-error --location --retry 3 --retry-delay 2 --output "$tmp" "$url" \
    || { rm -f "$tmp"; die "$file: download from $url failed"; }
  got=$(sha256_of "$tmp")
  if [ "$got" != "$want" ]; then
    rm -f "$tmp"
    die "$file: CHECKSUM MISMATCH, expected $want, got $got"
  fi
  mv "$tmp" "$path"
  say "$file: checksum ok"
}

# Ensure kotlin-stdlib-2.4.21.jar and kotlinx-coroutines-core-jvm-1.9.0.jar are present via
# classpath.sh.
if [ ! -f "$dir/kotlin-stdlib-2.4.21.jar" ] || [ ! -f "$dir/kotlinx-coroutines-core-jvm-1.9.0.jar" ]; then
  "$here/classpath.sh" >/dev/null
fi

fetch https://dl.google.com/dl/android/maven2 androidx.annotation annotation-jvm 1.9.1
fetch https://repo.maven.apache.org/maven2 com.google.errorprone error_prone_annotations 2.36.0
fetch https://repo.maven.apache.org/maven2 org.jetbrains annotations 26.0.1
fetch https://dl.google.com/dl/android/maven2 androidx.collection collection-jvm 1.6.0
fetch https://dl.google.com/dl/android/maven2 androidx.compose.runtime runtime-android 1.13.0 aar
fetch https://dl.google.com/dl/android/maven2 androidx.compose.runtime runtime-annotation-android 1.13.0 aar

android_home=${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}
if [ -z "$android_home" ] && [ -d /usr/local/lib/android/sdk ]; then
  android_home=/usr/local/lib/android/sdk
fi
[ -n "$android_home" ] || die "no ANDROID_HOME / ANDROID_SDK_ROOT set"
android_jar="$android_home/platforms/android-$sdk/android.jar"
[ -f "$android_jar" ] || die "$android_jar does not exist (install platforms;android-$sdk)"

mkdir -p "$(dirname "$list")"
{
  echo "$android_jar"
  echo "$dir/kotlin-stdlib-2.4.21.jar"
  echo "$dir/annotation-jvm-1.9.1.jar"
  echo "$dir/error_prone_annotations-2.36.0.jar"
  echo "$dir/annotations-26.0.1.jar"
  echo "$dir/kotlinx-coroutines-core-jvm-1.9.0.jar"
  echo "$dir/collection-jvm-1.6.0.jar"
  echo "$dir/runtime-android-1.13.0.aar"
  echo "$dir/runtime-annotation-android-1.13.0.aar"
} > "$list"
say "wrote $list"
echo "$list"
