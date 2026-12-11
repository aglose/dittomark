import os
"""Per module: rules, rules with at least one real finding, totals per input, timings. usage: coverage.py [2.x|1.x]"""
import json, glob, os, sys
from collections import Counter, defaultdict

D = os.environ.get('GL_DIFF_DIR', os.path.join(os.getcwd(), 'diff2'))
api = sys.argv[1] if len(sys.argv) > 1 else '2.x'
tot = Counter()
for b in sorted(glob.glob(D + '/work/*/build.json')):
    j = json.load(open(b))
    if j['rules'][0]['api'] != api: continue
    k = os.path.basename(os.path.dirname(b))
    rules = [r['id'] for r in j['rules']]
    real = Counter(); gl = Counter()
    per = {}
    td = tg = 0
    for jf in glob.glob(f'{D}/results/{k}/*.json'):
        n = os.path.basename(jf)[:-5]
        if '.' in n: continue
        r = json.load(open(jf))
        if 'real' not in r: continue
        per[n] = (r['files'], r['real'], r['greenlight'], r['both'], r['extra'], r['missed'])
        for x, c in r['by_rule_real'].items(): real[x] += c
        for x, c in r['by_rule_gl'].items(): gl[x] += c
        td += r['t_detekt']; tg += r['t_greenlight']
    exercised = [x for x in rules if real[x] > 0]
    exact = [x for x in rules if real[x] > 0 and gl[x] == real[x]]
    print(f"{k}: build={j['build']['version']}/{j['build']['mode']} rules={len(rules)} withRealFindings={len(exercised)} gl==real={len(exact)} unexercised={[x for x in rules if real[x]==0]} detekt={td:.1f}s greenlight={tg:.2f}s")
    for n, v in sorted(per.items()): print('    ', n, v)
    tot['rules'] += len(rules); tot['exercised'] += len(exercised); tot['exact'] += len(exact)
print(dict(tot))
