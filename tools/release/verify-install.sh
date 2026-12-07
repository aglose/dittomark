#!/bin/sh
# Installs a published release with scripts/install.sh, as a user does, and checks that the
# installed `dittomark --version` is that release (.github/workflows/release.yml, `verify-install`,
# once the draft is published):
#
#   tools/release/verify-install.sh TAG             here, into a fresh folder
#   tools/release/verify-install.sh TAG IMAGE...    in a fresh container of each image
#
# In a container (`docker run --rm` of the bare image: no Rust, no curl) it first installs curl and
# ca-certificates with the image's package manager (apk or apt-get), then runs this script there
# with this checkout's scripts/install.sh. No token is used: the repository is public, and
# install.sh only sends one if GH_TOKEN or GITHUB_TOKEN is set, which this script unsets.
#
# DITTOMARK_DOWNLOAD_URL (install.sh's own, e.g. a file:// folder of locally built archives) is
# passed through, for trying this without a release; a file:// folder is mounted into the
# containers at the same path.
set -eu

say() { echo "verify-install.sh: $*" >&2; }
die() { say "FAILED: $*"; [ -z "${GITHUB_ACTIONS:-}" ] || echo "::error title=install check::$*"; exit 1; }

[ $# -ge 1 ] || { echo "usage: $0 TAG [IMAGE...]" >&2; exit 2; }
tag=$1
shift
version=${tag#v}
root=$(cd "$(dirname "$0")/../.." && pwd)

# Inside a container: the package manager's curl first.
if [ "${DITTOMARK_VERIFY_IN_CONTAINER:-}" = 1 ]; then
  if command -v apk >/dev/null 2>&1; then
    apk add --no-cache -q curl ca-certificates >/dev/null
  elif command -v apt-get >/dev/null 2>&1; then
    apt-get update -qq >/dev/null
    DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends curl ca-certificates >/dev/null
  else
    die "no apk or apt-get in this image to install curl with"
  fi
  say "$(sed -n 's/^PRETTY_NAME=//p' /etc/os-release | tr -d '"'), $(uname -m)"
fi

if [ $# -gt 0 ]; then
  command -v docker >/dev/null 2>&1 || { say "no docker"; exit 2; }
  mount=
  case ${DITTOMARK_DOWNLOAD_URL:-} in
    file://*) mount=${DITTOMARK_DOWNLOAD_URL#file://} ;;
  esac
  failed=
  for image in "$@"; do
    say "== $image: $tag"
    # shellcheck disable=SC2086 # the optional mount: no arguments, or `-v DIR:DIR:ro`
    if docker run --rm -v "$root:/src:ro" ${mount:+-v "$mount:$mount:ro"} \
      -e DITTOMARK_VERIFY_IN_CONTAINER=1 -e DITTOMARK_DOWNLOAD_URL -e GITHUB_ACTIONS \
      "$image" sh /src/tools/release/verify-install.sh "$tag"; then
      say "ok: $image"
    else
      say "FAILED: $image"
      failed="$failed $image"
    fi
  done
  [ -z "$failed" ] || die "install.sh did not install $tag in:$failed"
  exit 0
fi

dir=$(mktemp -d "${TMPDIR:-/tmp}/dittomark-verify.XXXXXX")
trap 'rm -rf "$dir"' EXIT
unset GH_TOKEN GITHUB_TOKEN
DITTOMARK_VERSION=$tag DITTOMARK_INSTALL_DIR=$dir/bin sh "$root/scripts/install.sh" || die "install.sh failed"
[ -x "$dir/bin/dittomark" ] || die "install.sh left no $dir/bin/dittomark"
out=$("$dir/bin/dittomark" --version) || die "dittomark --version failed"
say "dittomark --version: $out"
case $out in
  "dittomark $version" | "dittomark $version "*) ;;
  *) die "dittomark --version printed '$out', not dittomark $version" ;;
esac
say "ok: $tag"
