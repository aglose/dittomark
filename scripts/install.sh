#!/bin/sh
# Installs the prebuilt dittomark binary from a GitHub release; no Rust toolchain needed.
#
#   curl -fsSL https://raw.githubusercontent.com/aglose/dittomark/main/scripts/install.sh | sh
#
# It picks the release archive for this machine (macOS or Linux, x86_64 or arm64; on Linux the
# glibc build when glibc is 2.28 or newer, else the static musl one), downloads it with the
# release's checksums.txt, checks its SHA-256 and only then installs `dittomark`.
#
# Environment:
#   DITTOMARK_VERSION      the release, `1.2.3` or `v1.2.3` (default: the latest)
#   DITTOMARK_INSTALL_DIR  where to put the binary (default: ~/.local/bin)
#   DITTOMARK_TARGET       the archive's target triple, instead of detecting it (e.g.
#                          x86_64-unknown-linux-musl)
#   DITTOMARK_LIBC         on Linux, `gnu` or `musl` instead of detecting it. The musl build is
#                          static (Alpine, distroless) but cannot load rule plugins.
#   GH_TOKEN / GITHUB_TOKEN  optional: sent to github.com only, against rate limits on shared CI
#                          runners
#   DITTOMARK_DOWNLOAD_URL a base URL (or file:// directory) holding the archives and
#                          checksums.txt, instead of the GitHub release (mirrors, tests)
#
# Windows: download dittomark-x86_64-pc-windows-msvc.zip from the release page instead.
set -eu

repo=aglose/dittomark

say() { echo "dittomark install: $*" >&2; }
die() { say "error: $*"; exit 1; }

# 0 if version $1 <= version $2.
version_le() {
  awk -v a="$1" -v b="$2" 'BEGIN {
    n = split(a, x, "."); m = split(b, y, ".");
    for (i = 1; i <= (n > m ? n : m); i++) {
      if ((x[i] + 0) < (y[i] + 0)) exit 0;
      if ((x[i] + 0) > (y[i] + 0)) exit 1;
    }
    exit 0
  }'
}

# gnu or musl: musl if the system's C library is musl, or a glibc older than the release's floor.
detect_libc() {
  if [ -n "${DITTOMARK_LIBC:-}" ]; then
    case $DITTOMARK_LIBC in
      gnu | musl) echo "$DITTOMARK_LIBC"; return ;;
      *) die "DITTOMARK_LIBC must be gnu or musl, not $DITTOMARK_LIBC" ;;
    esac
  fi
  if ldd --version 2>&1 | grep -qi musl || ls /lib/ld-musl-* >/dev/null 2>&1; then
    echo musl
    return
  fi
  glibc=$(getconf GNU_LIBC_VERSION 2>/dev/null | awk '{ print $2 }') || glibc=
  if [ -z "$glibc" ]; then
    glibc=$(ldd --version 2>/dev/null | head -n 1 | grep -o '[0-9][0-9]*\.[0-9][0-9]*$') || glibc=
  fi
  if [ -n "$glibc" ] && version_le 2.28 "$glibc"; then
    echo gnu
  else
    say "glibc ${glibc:-not found} (the glibc build needs 2.28): installing the static musl build"
    echo musl
  fi
}

detect_target() {
  if [ -n "${DITTOMARK_TARGET:-}" ]; then
    echo "$DITTOMARK_TARGET"
    return
  fi
  os=$(uname -s)
  arch=$(uname -m)
  case $arch in
    x86_64 | amd64) arch=x86_64 ;;
    aarch64 | arm64) arch=aarch64 ;;
    *) die "no release build for the $arch architecture (build from source: cargo install --git https://github.com/$repo)" ;;
  esac
  case $os in
    Darwin)
      # A shell running under Rosetta on Apple Silicon reports x86_64: install the native build.
      if [ "$arch" = x86_64 ] && [ "$(sysctl -n sysctl.proc_translated 2>/dev/null || echo 0)" = 1 ]; then
        arch=aarch64
      fi
      echo "$arch-apple-darwin"
      ;;
    Linux)
      libc=$(detect_libc)
      echo "$arch-unknown-linux-$libc"
      ;;
    MINGW* | MSYS* | CYGWIN* | Windows_NT)
      die "on Windows, download dittomark-x86_64-pc-windows-msvc.zip from https://github.com/$repo/releases" ;;
    *) die "no release build for $os" ;;
  esac
}

# download URL FILE
download() {
  auth=
  case $1 in
    https://github.com/*) auth=${GH_TOKEN:-${GITHUB_TOKEN:-}} ;;
  esac
  if command -v curl >/dev/null 2>&1; then
    if [ -n "$auth" ]; then
      curl --fail --silent --show-error --location --retry 3 --proto =https -H "Authorization: Bearer $auth" -o "$2" "$1"
    else
      curl --fail --silent --show-error --location --retry 3 -o "$2" "$1"
    fi
  elif command -v wget >/dev/null 2>&1; then
    case $1 in file://*) cp "${1#file://}" "$2"; return ;; esac
    if [ -n "$auth" ]; then
      wget -q --header "Authorization: Bearer $auth" -O "$2" "$1"
    else
      wget -q -O "$2" "$1"
    fi
  else
    die "needs curl or wget"
  fi
}

sha256_of() {
  if command -v sha256sum >/dev/null 2>&1; then sha256sum "$1" | awk '{ print $1 }'
  elif command -v shasum >/dev/null 2>&1; then shasum -a 256 "$1" | awk '{ print $1 }'
  elif command -v openssl >/dev/null 2>&1; then openssl dgst -sha256 "$1" | awk '{ print $NF }'
  else die "needs sha256sum, shasum or openssl to check the download"
  fi
}

main() {
  target=$(detect_target)
  asset=dittomark-$target.tar.gz
  version=${DITTOMARK_VERSION:-latest}
  if [ -n "${DITTOMARK_DOWNLOAD_URL:-}" ]; then
    base=${DITTOMARK_DOWNLOAD_URL%/}
  elif [ "$version" = latest ]; then
    base=https://github.com/$repo/releases/latest/download
  else
    base=https://github.com/$repo/releases/download/v${version#v}
  fi
  dir=${DITTOMARK_INSTALL_DIR:-$HOME/.local/bin}

  tmp=$(mktemp -d 2>/dev/null || mktemp -d -t dittomark)
  trap 'rm -rf "$tmp"' EXIT INT TERM

  say "downloading $asset ($version) from $base"
  download "$base/$asset" "$tmp/$asset" || die "could not download $base/$asset"
  download "$base/checksums.txt" "$tmp/checksums.txt" || die "could not download $base/checksums.txt"

  want=$(awk -v f="$asset" '$2 == f || $2 == "*" f { print $1 }' "$tmp/checksums.txt")
  [ -n "$want" ] || die "checksums.txt lists no $asset"
  got=$(sha256_of "$tmp/$asset")
  [ "$got" = "$want" ] || die "CHECKSUM MISMATCH for $asset: expected $want, got $got; nothing installed"
  say "checksum ok ($got)"

  mkdir -p "$tmp/x"
  tar -xzf "$tmp/$asset" -C "$tmp/x" dittomark || die "$asset holds no dittomark"
  mkdir -p "$dir" || die "cannot create $dir"
  # Copied beside the old binary, then renamed over it: a running dittomark is never half-written.
  cp "$tmp/x/dittomark" "$dir/.dittomark.new.$$" || die "cannot write to $dir (set DITTOMARK_INSTALL_DIR)"
  chmod 755 "$dir/.dittomark.new.$$"
  mv -f "$dir/.dittomark.new.$$" "$dir/dittomark"
  say "installed $dir/dittomark ($target)"

  case ":$PATH:" in
    *":$dir:"*) ;;
    *) say "$dir is not on your PATH; add it, e.g.: export PATH=\"$dir:\$PATH\"" ;;
  esac
}

main "$@"
