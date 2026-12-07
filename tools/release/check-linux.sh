#!/bin/sh
# The release gate for the Linux binaries (.github/workflows/release.yml, `publish`):
#
#   tools/release/check-linux.sh TARGET BINARY
#
# - *-linux-gnu: every GLIBC_x.y version the binary needs (readelf's version-needs section, which
#   is what the dynamic loader checks at startup) is at most GLIBC_FLOOR (default 2.28: built in
#   manylinux_2_28, so it starts on RHEL/Alma/Rocky 8, Debian 10+, Ubuntu 20.04+, Amazon Linux
#   2023). A binary that needs a newer glibc fails with "version `GLIBC_2.xx' not found" there.
# - *-linux-musl: fully static, no shared library needed at all.
#
# Needs `readelf` (binutils) or `llvm-readelf`; either reads an ELF of any architecture.
set -eu

[ $# -eq 2 ] || { echo "usage: $0 TARGET BINARY" >&2; exit 2; }
target=$1
bin=$2
floor=${GLIBC_FLOOR:-2.28}

if command -v readelf >/dev/null 2>&1; then readelf=readelf
elif command -v llvm-readelf >/dev/null 2>&1; then readelf=llvm-readelf
else echo "check-linux.sh: no readelf" >&2; exit 2
fi

# 0 if version $1 <= version $2 (x.y or x.y.z).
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

case $target in
  *-linux-gnu)
    needed=$("$readelf" -W -V "$bin" | grep -o 'GLIBC_[0-9][0-9.]*' | sed 's/^GLIBC_//' | sort -u)
    [ -n "$needed" ] || { echo "$bin: no GLIBC version needs at all; is it a glibc binary?" >&2; exit 1; }
    max=
    for v in $needed; do
      if [ -z "$max" ] || ! version_le "$v" "$max"; then max=$v; fi
    done
    echo "$bin: needs glibc $max at most (floor $floor); versions: $(echo "$needed" | tr '\n' ' ')"
    if ! version_le "$max" "$floor"; then
      echo "$bin: needs GLIBC_$max, newer than the floor GLIBC_$floor; symbols:" >&2
      "$readelf" -W --dyn-syms "$bin" | grep -E "GLIBC_($(echo "$needed" | while read -r v; do version_le "$v" "$floor" || printf '%s|' "$v"; done | sed 's/|$//; s/\./\\./g'))\b" >&2 || true
      [ -z "${GITHUB_ACTIONS:-}" ] || echo "::error title=glibc floor::$target needs GLIBC_$max, newer than GLIBC_$floor"
      exit 1
    fi
    ;;
  *-linux-musl)
    if "$readelf" -W -d "$bin" 2>/dev/null | grep -q '(NEEDED)'; then
      echo "$bin: not static; it needs:" >&2
      "$readelf" -W -d "$bin" | grep '(NEEDED)' >&2
      [ -z "${GITHUB_ACTIONS:-}" ] || echo "::error title=static musl::$target links shared libraries"
      exit 1
    fi
    echo "$bin: static (no shared library needed)"
    ;;
  *)
    echo "check-linux.sh: $target is not a Linux target" >&2
    exit 2
    ;;
esac
