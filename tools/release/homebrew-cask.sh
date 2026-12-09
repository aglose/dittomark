#!/bin/sh
# Renders the Homebrew cask of a release (.github/workflows/release.yml, job `tap`):
#
#   tools/release/homebrew-cask.sh VERSION CHECKSUMS [TEMPLATE] > greenlight.rb
#
# VERSION without the `v`; CHECKSUMS is the release's checksums.txt (sha256sum format); TEMPLATE
# defaults to packaging/homebrew/greenlight.rb. Each @SHA256_<target>@ becomes the checksum of
# greenlight-<target>.tar.gz and @VERSION@ the version. Fails, writing nothing, if a checksum is
# missing or malformed or any placeholder is left.
set -eu

[ $# -ge 2 ] || { echo "usage: $0 VERSION CHECKSUMS [TEMPLATE]" >&2; exit 2; }
version=${1#v}
sums=$2
template=${3:-$(dirname "$0")/../../packaging/homebrew/greenlight.rb}

die() { echo "homebrew-cask.sh: $*" >&2; exit 1; }

printf '%s\n' "$version" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+([-+][0-9A-Za-z.-]+)?$' || die "bad version: $version"
[ -f "$sums" ] || die "no $sums"
[ -f "$template" ] || die "no $template"

script="s/@VERSION@/$version/g"
# Target triples have no spaces.
# shellcheck disable=SC2013
for target in $(grep -o '@SHA256_[^@]*@' "$template" | sed 's/^@SHA256_//; s/@$//' | sort -u); do
  # `sha256sum` writes "SUM  NAME" (or "SUM *NAME" in binary mode).
  sha=$(awk -v f="greenlight-$target.tar.gz" '$2 == f || $2 == "*" f { print $1 }' "$sums")
  printf '%s\n' "$sha" | grep -Eq '^[0-9a-f]{64}$' || die "no checksum for greenlight-$target.tar.gz in $sums"
  script="$script;s/@SHA256_$target@/$sha/g"
done

out=$(sed "$script" "$template")
left=$(printf '%s\n' "$out" | grep -o '@[A-Z0-9_]*[^@ ]*@' || true)
[ -z "$left" ] || die "placeholders left: $left"
printf '%s\n' "$out"
