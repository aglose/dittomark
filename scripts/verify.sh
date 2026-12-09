#!/bin/bash
# The whole fidelity check: unit tests, every fixture against its saved real-tool report, and every
# implemented rule against the four project oracles. Prints one summary line per part and exits
# non-zero if anything differs. Run from the crate root (or any copy of it).
#   scripts/verify.sh            everything
#   scripts/verify.sh quick      unit tests and fixtures only
set -u
cd "$(dirname "$0")/.."
export PATH=/opt/homebrew/opt/rustup/bin:$PATH
S=/private/tmp/claude-501/s/745839119948/scratchpad
H=/Users/aglose/AndroidStudioProjects/HomeSafe
E=$S/oss/element-x-android
OUT=${VERIFY_OUT:-target/verify}
mkdir -p "$OUT"
fail=0
cargo build --release -q 2>&1 | grep -E '^(error|warning: unused)' && fail=1
cargo test --release -q --lib 2>&1 | grep -E 'test result|FAILED|panicked' | sed 's/^/unit: /'
cargo test --release -q --test parser 2>&1 | grep -E 'test result|FAILED|panicked' | sed 's/^/parser: /'
cargo test --release -q --test fixtures -- --nocapture > "$OUT/fixtures.txt" 2>&1 || fail=1
grep -oE '(detekt|lint|custom) fixtures: .*' "$OUT/fixtures.txt" | sed 's/^/fixtures: /'
[ "${1:-}" = quick ] && exit $fail
L=./target/release/greenlight
$L parity "$H" --config scripts/no-config.toml --all-rules --include '*/src/**/*.kt,features/*/src/**/*.kt' --detekt-report $S/oracle/homesafe-detekt-all.xml --examples > "$OUT/hs-detekt.txt" 2>&1 || fail=1
# The Element X detekt oracle was made with every *.kts excluded; HomeSafe's included only *.kt.
$L parity "$E" --all-rules --exclude 'tools/**,**/build/**,**/*.kts' --detekt-report $S/oracle/elementx-detekt-all.xml --examples > "$OUT/ex-detekt.txt" 2>&1 || fail=1
$L parity $S/bench/homesafe-copy --min-sdk 33 --lint-report $S/oracle/homesafe-lint-full.norm.xml --examples > "$OUT/hs-lint.txt" 2>&1 || fail=1
$L parity "$E" --exclude 'tools/**' --min-sdk 24 --lint-config "$E/tools/lint/lint.xml" --lint-report $S/oracle/elementx-lint-full.xml --examples > "$OUT/ex-lint.txt" 2>&1 || fail=1
# compose-rules 0.6.8 (detekt 2.0.0-alpha.6 with the plugin, the plugin's default configuration).
$L parity "$H" --config scripts/no-config.toml --detekt-config $S/compose/default.yml --include '*/src/**/*.kt,features/*/src/**/*.kt' --only-set Compose --detekt-report $S/oracle/homesafe-compose-default.xml --examples > "$OUT/hs-compose.txt" 2>&1 || fail=1
$L parity "$E" --detekt-config $S/compose/default.yml --exclude 'tools/**,**/build/**' --only-set Compose --detekt-report $S/oracle/elementx-compose-default.xml --examples > "$OUT/ex-compose.txt" 2>&1 || fail=1
for f in hs-detekt ex-detekt hs-lint ex-lint hs-compose ex-compose; do
  echo "$f: $(tail -1 "$OUT/$f.txt")"
  grep -E 'DIFFERS' "$OUT/$f.txt" | sed "s/^/  $f /"
done
echo "details in $OUT/"
exit $fail
