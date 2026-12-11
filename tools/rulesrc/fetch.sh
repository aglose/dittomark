#!/bin/sh
# Fetches and SHA-256 verifies pinned detekt-cli all-jars for WP02 oracle tooling.
# Modeled on tools/ci/classpath.sh: a jar whose checksum does not match jars.sha256 is never used.
#
# Usage:
#   tools/rulesrc/fetch.sh 2.0.0-alpha.7   # prints verified jar path on stdout
#   tools/rulesrc/fetch.sh 2.0.0-alpha.5
#   tools/rulesrc/fetch.sh 1.23.8
#   tools/rulesrc/fetch.sh --all           # verifies all three, prints one path per line
#
# Environment:
#   GREENLIGHT_RULESRC_JARS  cache directory (default: target/rulesrc-jars in repo root)
#   DETEKT_LOCAL_JARS_DIR    optional pre-populated local jar dir checked before downloading
#                            (default: /tmp/greenlight-triage/detekt-baseline/jars)
#   GREENLIGHT_RULESRC_SUMS  checksums file (default: jars.sha256 beside this script)
#   MAVEN_REPO               Maven repository fallback (default: https://repo.maven.apache.org/maven2)
set -eu

here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
dir=${GREENLIGHT_RULESRC_JARS:-$root/target/rulesrc-jars}
local_dir=${DETEKT_LOCAL_JARS_DIR:-/tmp/greenlight-triage/detekt-baseline/jars}
sums=${GREENLIGHT_RULESRC_SUMS:-$here/jars.sha256}
maven_repo=${MAVEN_REPO:-https://repo.maven.apache.org/maven2}

say() { echo "fetch.sh: $*" >&2; }
die() { say "$*"; exit 1; }

sha256_of() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d' ' -f1
  else
    shasum -a 256 "$1" | cut -d' ' -f1
  fi
}

wanted() {
  w=$(awk -v f="$1" '$2 == f { print $1 }' "$sums")
  [ -n "$w" ] || die "no checksum for $1 in $sums"
  echo "$w"
}

maven_url_for() {
  ver=$1
  file=$2
  case "$ver" in
    1.*)
      echo "$maven_repo/io/gitlab/arturbosch/detekt/detekt-cli/$ver/$file"
      ;;
    *)
      echo "$maven_repo/dev/detekt/detekt-cli/$ver/$file"
      ;;
  esac
}

github_url_for() {
  ver=$1
  file=$2
  echo "https://github.com/detekt/detekt/releases/download/v$ver/$file"
}

fetch_version() {
  ver=$1
  file="detekt-cli-$ver-all.jar"
  want=$(wanted "$file")
  path="$dir/$file"

  if [ -f "$path" ] && [ "$(sha256_of "$path")" = "$want" ]; then
    say "$file: present in cache, checksum ok"
    echo "$path"
    return
  fi

  if [ -f "$path" ]; then
    say "$file: cached checksum differs, removing"
    rm -f "$path"
  fi

  mkdir -p "$dir"

  # Check pre-downloaded local directory before hitting the network.
  if [ -n "$local_dir" ] && [ -f "$local_dir/$file" ]; then
    got=$(sha256_of "$local_dir/$file")
    if [ "$got" = "$want" ]; then
      say "$file: copying verified jar from $local_dir"
      cp "$local_dir/$file" "$path.part.$$"
      mv "$path.part.$$" "$path"
      echo "$path"
      return
    else
      say "$file: $local_dir/$file checksum mismatch (got $got, want $want), skipping local copy"
    fi
  fi

  tmp="$path.part.$$"
  gh_url=$(github_url_for "$ver" "$file")
  mv_url=$(maven_url_for "$ver" "$file")

  say "$file: downloading $gh_url"
  if ! curl --fail --silent --show-error --location --retry 3 --retry-delay 2 --output "$tmp" "$gh_url"; then
    rm -f "$tmp"
    say "$file: GitHub release failed, trying Maven Central $mv_url"
    curl --fail --silent --show-error --location --retry 3 --retry-delay 2 --output "$tmp" "$mv_url" \
      || { rm -f "$tmp"; die "$file: download failed from both GitHub and Maven Central"; }
  fi

  got=$(sha256_of "$tmp")
  if [ "$got" != "$want" ]; then
    rm -f "$tmp"
    die "$file: CHECKSUM MISMATCH, expected $want, got $got"
  fi
  mv "$tmp" "$path"
  say "$file: checksum ok"
  echo "$path"
}

if [ $# -eq 0 ] || [ "${1:-}" = "--all" ]; then
  fetch_version 2.0.0-alpha.7
  fetch_version 2.0.0-alpha.5
  fetch_version 1.23.8
else
  for v in "$@"; do
    fetch_version "$v"
  done
fi
