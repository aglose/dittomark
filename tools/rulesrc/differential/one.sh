#!/bin/sh
# usage: one.sh MODULE-KEY ONLY-IDS FILE...   run greenlight on a scratch dir holding just those files
D=${GL_DIFF_DIR:-$PWD/diff2}
G=${GL_BIN:-${GL_REPO:-$PWD}/target/release/greenlight}
K=$1
IDS=$2
shift 2
R=$(python3 -I -c "import json;j=json.load(open('$D/work/$K/build.json'));print('$HOME/scratch/detekt-custom-corpus/'+j['repo']+'/'+j['source'])")
rm -rf /tmp/one-dir
mkdir -p /tmp/one-dir
for f in "$@"; do cp "$f" /tmp/one-dir/; done
$G check /tmp/one-dir --config "$D/work/$K/greenlight.toml" --rule-sources "$R" --detekt-config "$D/work/$K/detekt.yml" --only "$IDS" --no-baseline --format json --exit-zero 2>&1 | cut -c1-400
