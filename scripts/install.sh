#!/bin/sh
# Installs the prebuilt greenlight binary from a GitHub release; no Rust toolchain needed.
#
#   curl -fsSL https://github.com/aglose/greenlight/releases/latest/download/install.sh | sh
#
# Each release carries this script as its `install.sh` asset, with that release as its default
# version: .../releases/download/v1.2.3/install.sh installs exactly 1.2.3.
#
# It picks the release archive for this machine (macOS or Linux, x86_64 or arm64; on Linux the
# glibc build when glibc is 2.28 or newer, else the static musl one), downloads it with the
# release's checksums.txt, checks its SHA-256 and only then installs `greenlight`.
#
# Environment:
#   GREENLIGHT_VERSION      the release, `1.2.3` or `v1.2.3` (default: the release this script
#                          came with, or the latest)
#   GREENLIGHT_INSTALL_DIR  where to put the binary (default: ~/.local/bin)
#   GREENLIGHT_TARGET       the archive's target triple, instead of detecting it (e.g.
#                          x86_64-unknown-linux-musl)
#   GREENLIGHT_LIBC         on Linux, `gnu` or `musl` instead of detecting it. The musl build is
#                          static (Alpine, distroless) but cannot load rule plugins.
#   GH_TOKEN / GITHUB_TOKEN  optional: sent to github.com only, against rate limits on shared CI
#                          runners
#   GREENLIGHT_DOWNLOAD_URL a base URL (or file:// directory) holding the archives and
#                          checksums.txt, instead of the GitHub release (mirrors, tests)
#
# Windows: install.ps1, the PowerShell twin of this script.
set -eu

repo=aglose/greenlight
# Set to the tag in each release's copy of this script (.github/workflows/release.yml, `draft`).
default_version=latest

say() { echo "greenlight install: $*" >&2; }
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
  if [ -n "${GREENLIGHT_LIBC:-}" ]; then
    case $GREENLIGHT_LIBC in
      gnu | musl) echo "$GREENLIGHT_LIBC"; return ;;
      *) die "GREENLIGHT_LIBC must be gnu or musl, not $GREENLIGHT_LIBC" ;;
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
  if [ -n "${GREENLIGHT_TARGET:-}" ]; then
    echo "$GREENLIGHT_TARGET"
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
      die "on Windows, run in PowerShell: irm https://github.com/$repo/releases/latest/download/install.ps1 | iex" ;;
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
  asset=greenlight-$target.tar.gz
  version=${GREENLIGHT_VERSION:-$default_version}
  if [ -n "${GREENLIGHT_DOWNLOAD_URL:-}" ]; then
    base=${GREENLIGHT_DOWNLOAD_URL%/}
  elif [ "$version" = latest ]; then
    base=https://github.com/$repo/releases/latest/download
  else
    base=https://github.com/$repo/releases/download/v${version#v}
  fi
  dir=${GREENLIGHT_INSTALL_DIR:-$HOME/.local/bin}

  tmp=$(mktemp -d 2>/dev/null || mktemp -d -t greenlight)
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
  tar -xzf "$tmp/$asset" -C "$tmp/x" greenlight || die "$asset holds no greenlight"
  mkdir -p "$dir" || die "cannot create $dir"
  # Copied beside the old binary, then renamed over it: a running greenlight is never half-written.
  cp "$tmp/x/greenlight" "$dir/.greenlight.new.$$" || die "cannot write to $dir (set GREENLIGHT_INSTALL_DIR)"
  chmod 755 "$dir/.greenlight.new.$$"
  mv -f "$dir/.greenlight.new.$$" "$dir/greenlight"
  say "installed $dir/greenlight ($target)"

  case ":$PATH:" in
    *":$dir:"*) ;;
    *)
      say "$dir is not on your PATH. Add it for new shells with:"
      # shellcheck disable=SC2088 # printed for the user to run, so `~` stays as it is
      case ${SHELL:-} in
        */zsh) rc='~/.zshrc' ;;
        */bash) rc='~/.bashrc' ;;
        *) rc='~/.profile' ;;
      esac
      case ${SHELL:-} in
        */fish) say "  fish_add_path $dir" ;;
        *) say "  echo 'export PATH=\"$dir:\$PATH\"' >> $rc" ;;
      esac
      ;;
  esac
}

main "$@"
