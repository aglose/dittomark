import os
"""Timings and totals from a run log (the non-cached one). usage: timing.py run4.log"""
import re, sys, ast
from collections import defaultdict
D = os.environ.get('GL_DIFF_DIR', os.path.join(os.getcwd(), 'diff2'))
rows = defaultdict(dict)
for line in open(D + '/' + sys.argv[1]):
    m = re.match(r'(\S+) (\S+) (\{.*\})\s*$', line)
    if not m: continue
    d = ast.literal_eval(m.group(3))
    rows[m.group(1)][m.group(2)] = d
tot = defaultdict(float)
for k, v in rows.items():
    td = sum(x['t_detekt'] for x in v.values())
    tg = sum(x['t_greenlight'] for x in v.values())
    print(f'{k[:48]:48} detekt {td:7.1f}s greenlight {tg:6.2f}s  real {sum(x["real"] for x in v.values()):6} gl {sum(x["greenlight"] for x in v.values()):6} extra {sum(x["extra"] for x in v.values())} missed {sum(x["missed"] for x in v.values())}')
    for x in v.values():
        tot['td'] += x['t_detekt']; tot['tg'] += x['t_greenlight']; tot['real'] += x['real']; tot['gl'] += x['greenlight']; tot['extra'] += x['extra']; tot['missed'] += x['missed']; tot['runs'] += 1
        for kk in ('elementx', 'fixtures', 'local'):
            pass
print(dict(tot))
for inp in ('elementx', 'fixtures', 'local', 'snippets', 'snippets-all'):
    xs = [v[inp] for v in rows.values() if inp in v]
    print(inp, 'runs', len(xs), 'files', xs[0]['files'], 'detekt mean %.1fs' % (sum(x['t_detekt'] for x in xs) / len(xs)), 'greenlight mean %.2fs' % (sum(x['t_greenlight'] for x in xs) / len(xs)))
