import os
"""Classify every missed finding (all of them): syntax error skip / view skip / run-time stop / other.
usage: analyze2.py  -> table + results/classes.json"""
import json, glob, os, re, subprocess
from collections import Counter, defaultdict

D = os.environ.get('GL_DIFF_DIR', os.path.join(os.getcwd(), 'diff2'))
G = os.environ.get('GL_BIN', os.path.join(os.environ.get('GL_REPO', os.getcwd()), 'target/release/greenlight'))
INP = {'elementx': D + '/inputs/elementx', 'fixtures': D + '/inputs/fixtures', 'local': D + '/inputs/local', 'snippets-all': D + '/inputs/snippets-all'}
cache = {}
API = {k: ('2' if k in json.load(open(D + '/results/summary-2.x.json')) else '1') for k in os.listdir(D + '/results') if os.path.isdir(D + '/results/' + k)}

def skip_kind(path, api='2'):
    if (path, api) not in cache:
        r = subprocess.run([G, 'parse-check', path], capture_output=True, text=True)
        m = re.search(r'(\d+) files with errors', r.stdout)
        if m and int(m.group(1)) > 0:
            cache[(path, api)] = 'syntax error in greenlight tree'
        else:
            r2 = subprocess.run([G, 'dump', '--psi-members', '--api', api, path], capture_output=True, text=True)
            cache[(path, api)] = 'view skipped (compiler rejects / unmodelled)' if 'source rules skip it' in r2.stdout + r2.stderr else None
    return cache[(path, api)]

out = {}
for f in sorted(glob.glob(D + '/results/*/*.json')):
    n = os.path.basename(f)[:-5]
    if '.' in n or n.startswith('summary'): continue
    k = os.path.basename(os.path.dirname(f))
    j = json.load(open(f))
    if 'missed_by_file' not in j: continue
    base = INP.get(n, D + '/inputs/snippets/' + k)
    stops = set(re.findall(r'warning: rule sources: \S+ > (\S+) stopped', open(f[:-5] + '.gl.log').read()))
    cats = Counter()
    other = []
    for fr, cnt in j['missed_by_file'].items():
        file, rule = fr.rsplit('|', 1)
        p = os.path.join(base, file)
        sk = skip_kind(p, API[k]) if os.path.exists(p) else None
        if sk: cats[sk] += cnt
        elif rule in stops: cats['run-time stop of the rule'] += cnt
        else:
            cats['other'] += cnt
            other.append((file, rule, cnt))
    out[f'{k}/{n}'] = dict(missed=j['missed'], cats=dict(cats), other=other[:10], stops=sorted(stops))
    if j['missed']:
        print(k[:34], n, j['missed'], dict(cats), other[:5])
json.dump(out, open(D + '/results/classes.json', 'w'), indent=1)
