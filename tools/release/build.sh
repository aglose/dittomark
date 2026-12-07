#!/bin/sh
# Builds one release binary and its archive, as .github/workflows/release.yml does for each target.
#
#   tools/release/build.sh TARGET [--pgo]
#
# Writes dist/dittomark-TARGET.tar.gz (the bare `dittomark` at its root), or for Windows
# dist/dittomark-TARGET.zip (`dittomark.exe` at its root). The asset names are a contract:
# action.yml, scripts/install.sh, Cargo.toml's binstall metadata and the Homebrew formula
# download them by these names.
#
# --pgo: profile-guided optimization. An instrumented build is run over tests/fixtures (detekt,
# lint, ktlint and type fixtures: the lexer, parser, resolver and rules on real code), its
# profiles merged with the toolchain's llvm-profdata (`rustup component add llvm-tools`), and the
# release rebuilt with them. It needs a binary the build machine can run (no cross builds). If any
# step of it fails, the plain release build is made instead and a warning says so: a release is
# never held up by its optimization.
set -eu
cd "$(dirname "$0")/../.."

[ $# -ge 1 ] || { echo "usage: $0 TARGET [--pgo]" >&2; exit 2; }
target=$1
pgo=${2:-}

case $target in
  *windows*) exe=dittomark.exe ;;
  *) exe=dittomark ;;
esac

say() { echo "build.sh: $*" >&2; }
warn() {
  say "warning: $*"
  # A GitHub Actions annotation, so a release without PGO is visible on the run's summary.
  [ -z "${GITHUB_ACTIONS:-}" ] || echo "::warning title=PGO skipped for $target::$*"
}

# The native form of a path, for rustc and llvm-profdata on Windows (Git Bash's /d/a/... is not).
native() {
  if command -v cygpath >/dev/null 2>&1; then cygpath -m "$1"; else printf '%s\n' "$1"; fi
}

# Unset RUSTFLAGS from the environment is fine; one that is set is kept and added to.
base_flags=${RUSTFLAGS:-}
flags() { printf '%s' "${base_flags:+$base_flags }$1"; }

build() {
  # $1: extra RUSTFLAGS, $2: target directory.
  RUSTFLAGS=$(flags "$1") cargo build --locked --release --target "$target" --target-dir "$2" --bin dittomark
}

pgo_build() {
  host=$(rustc -vV | sed -n 's/^host: //p')
  profdata=$(rustc --print sysroot)/lib/rustlib/$host/bin/llvm-profdata
  [ -f "$profdata" ] || [ -f "$profdata.exe" ] || { warn "no llvm-profdata (rustup component add llvm-tools)"; return 1; }
  [ -f "$profdata" ] || profdata=$profdata.exe

  prof=$PWD/target/pgo-profiles/$target
  rm -rf "$prof"
  mkdir -p "$prof"
  prof_n=$(native "$prof")

  say "PGO 1/3: instrumented build"
  build "-Cprofile-generate=$prof_n" target/pgo-instrumented || { warn "the instrumented build failed"; return 1; }
  inst=target/pgo-instrumented/$target/release/$exe

  say "PGO 2/3: running over tests/fixtures"
  # Exit 1 (findings) is what these runs are for. A run that aborts (a panic: the release profile
  # has panic = "abort") writes no profile, so that fixture set is run again a case at a time, and
  # only the crashing cases are lost.
  LLVM_PROFILE_FILE="$prof_n/dittomark-%p-%m.profraw"
  export LLVM_PROFILE_FILE
  check() {
    rc=0
    "$inst" check "$1" --all-rules --ktlint --no-baseline --quiet >/dev/null 2>&1 || rc=$?
    [ "$rc" -le 2 ]
  }
  for dir in tests/fixtures/*/; do
    dir=${dir%/}
    say "  check $dir"
    check "$dir" && continue
    say "  $dir: the run aborted (exit $rc); again, one case at a time"
    lost=0
    for case_dir in "$dir"/*/; do
      check "${case_dir%/}" || lost=$((lost + 1))
    done
    [ "$lost" -eq 0 ] || say "  $dir: $lost cases aborted"
  done
  "$inst" fix tests/fixtures/ktlint-fix --dry-run --quiet >/dev/null 2>&1 || true
  "$inst" rules >/dev/null 2>&1 || true
  unset LLVM_PROFILE_FILE
  set -- "$prof"/*.profraw
  [ -f "$1" ] || { warn "the instrumented binary wrote no profiles"; return 1; }
  say "  $# profiles"

  say "PGO 3/3: merge, and the optimized build"
  "$profdata" merge -o "$prof/merged.profdata" "$prof"/*.profraw || { warn "llvm-profdata merge failed"; return 1; }
  build "-Cprofile-use=$(native "$prof/merged.profdata")" target || { warn "the profile-use build failed"; return 1; }
}

start=$(date +%s)
if [ "$pgo" = --pgo ]; then
  pgo_build || { say "plain release build instead"; build "" target; }
else
  build "" target
fi
# What the build cost, PGO or not, for comparing the two in the release run's logs.
say "build of $target${pgo:+ ($pgo)}: $(($(date +%s) - start)) s"

bin=target/$target/release/$exe
[ -f "$bin" ] || { say "no $bin"; exit 1; }

mkdir -p dist
case $target in
  *windows*)
    zip=$PWD/dist/dittomark-$target.zip
    rm -f "$zip"
    # From the binary's own directory, so it is at the archive's root.
    if command -v 7z >/dev/null 2>&1; then
      (cd "target/$target/release" && 7z a -tzip -bd "$(native "$zip")" "$exe" >/dev/null)
    else
      (cd "target/$target/release" && powershell.exe -NoProfile -Command "Compress-Archive -Path '$exe' -DestinationPath '$(native "$zip")'")
    fi
    say "wrote dist/dittomark-$target.zip"
    ;;
  *)
    tar -czf "dist/dittomark-$target.tar.gz" -C "target/$target/release" dittomark
    say "wrote dist/dittomark-$target.tar.gz"
    ;;
esac
