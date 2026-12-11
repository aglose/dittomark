import os
"""Baseline signatures: every detekt baseline entry greenlight does not match must be explained by a missed finding
of the same rule in a file of that base name (detekt's baseline keys on the base name), else it is a signature mismatch."""
import json, glob, os, re

D = os.environ.get('GL_DIFF_DIR', os.path.join(os.getcwd(), 'diff2'))
tot_entries = tot_matched = tot_unmatched = 0
unexplained = []
listed = 0
for jf in sorted(glob.glob(D + '/results/*/*.json')):
    n = os.path.basename(jf)[:-5]
    if '.' in n or n.startswith('summary') or n == 'classes': continue
    k = os.path.basename(os.path.dirname(jf))
    j = json.load(open(jf))
    b = j.get('baseline', {})
    tot_entries += b.get('entries', 0)
    tot_matched += b.get('matched', 0)
    tot_unmatched += b.get('unmatched', 0)
    f = f'{D}/results/{k}/{n}.gl-import.txt'
    if not os.path.exists(f): continue
    missed_pairs = {(os.path.basename(x.rsplit('|', 1)[0]), x.rsplit('|', 1)[1]) for x in j.get('missed_by_file', {})}
    for line in open(f):
        m = re.match(r'\s+\S+\.xml: (\w+):([^:]*):(.*?)(\s+\[greenlight .*)?$', line.rstrip('\n'))
        if not m: continue
        listed += 1
        rule, fname = m.group(1), m.group(2)
        if (fname, rule) not in missed_pairs:
            unexplained.append((k[:25], n, rule, fname, m.group(3)[:80]))
print('baseline entries', tot_entries, 'matched', tot_matched, 'unmatched', tot_unmatched, 'listed', listed, 'unexplained', len(unexplained))
for u in unexplained[:40]:
    print(u)
