#!/bin/bash
# Make or refresh a ktlint fixture's expected.xml with real ktlint, then compare greenlight with it.
#   tools/ktlint/fixture.sh DIR...      (DIR = tests/fixtures/ktlint/<rule>[--<variant>])
# Needs a release build (cargo build --release).
set -eu
cd "$(dirname "$0")/../.."
for d in "$@"; do
  d=${d%/}
  name=$(basename "$d")
  rule="standard:${name%%--*}"
  if [ "${name%%--*}" = ktlint-suppression ]; then rule="internal:ktlint-suppression"; fi
  [ -f "$d/.editorconfig" ] || printf 'root = true\n\n[*.{kt,kts}]\n' > "$d/.editorconfig"
  tools/ktlint/run.sh lint --out "$d/expected.xml" "$d" 2>/dev/null
  # File names relative to the fixture, so the fixture holds in any checkout.
  abs="$(cd "$d" && pwd)/"
  sed -i '' "s|name=\"$abs|name=\"|" "$d/expected.xml"
  echo "== $name: $(grep -c "source=\"$rule\"" "$d/expected.xml") findings of $rule"
  target/release/greenlight parity "$d" --only "$rule" --ktlint-report "$d/expected.xml" --exclude expected.xml --examples | grep -v '^$' | grep -v 'rules compared' || true
done
