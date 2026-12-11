#!/bin/sh
# One-command regeneration of all WP02 oracle artifacts (jars, reflection tables,
# probe outputs across 2.0.0-alpha.7 / 2.0.0-alpha.5 / 1.23.8, and parser member goldens).
#
# Usage:
#   tools/rulesrc/regen-all.sh
set -eu

here=$(cd "$(dirname "$0")" && pwd)

echo "== 1/4: Verify/fetch pinned detekt-cli jars ==" >&2
sh "$here/fetch.sh" --all >/dev/null

echo "== 2/4: Generate KtElement hierarchy & KtVisitor delegation tables ==" >&2
sh "$here/gen-tables.sh"

echo "== 3/4: Run probe rule sets on 2.0.0-alpha.7, 2.0.0-alpha.5, and 1.23.8 ==" >&2
sh "$here/run-probes.sh"

echo "== 4/4: Generate tests/rulesrc/members/*.members goldens ==" >&2
sh "$here/members-dump.sh" --corpus

echo "regen-all.sh: done." >&2
