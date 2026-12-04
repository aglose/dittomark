#!/bin/bash
# cold.sh <project-dir> <label> <gradle args…>
#
# One CI-like Gradle run, for measuring what detekt and lint jobs cost: nothing built before, no
# Gradle daemon, no build cache, no configuration cache; dependencies already downloaded (as a CI
# runner's dependency cache gives). Appends "<label> exit=… wall=…s" to bench/results/summary.txt.
#
# It DELETES every directory named build, .gradle and .kotlin under <project-dir>: run it on a
# scratch clone, never on a working copy.
#
#   bench/cold.sh ~/scratch/repo repo-detekt-1 detekt
#   bench/cold.sh ~/scratch/repo repo-lint-1 :app:lintDebug
#   CC_FLAG="" bench/cold.sh …     # keep the configuration cache on (if the project needs it)
set -u
dir="$1"; label="$2"; shift 2
out="$(cd "$(dirname "$0")" && pwd)/results"; mkdir -p "$out"
cd "$dir" || exit 1
find . -type d \( -name build -o -name .gradle -o -name .kotlin \) -prune -exec rm -rf {} + 2>/dev/null
start=$(python3 -c 'import time; print(time.time())')
./gradlew "$@" --no-daemon --no-build-cache ${CC_FLAG---no-configuration-cache} > "$out/$label.log" 2>&1
code=$?
end=$(python3 -c 'import time; print(time.time())')
secs=$(python3 -c "print(round($end-$start,1))")
echo "$label exit=$code wall=${secs}s $(grep -E 'BUILD (SUCCESSFUL|FAILED)|actionable task' "$out/$label.log" | tr '\n' ' ')" | tee -a "$out/summary.txt"
