#!/usr/bin/env python3
"""usage: mkconfig.py <default-detekt-config.yml> <type-rules.txt> [Rule...] : a config with those type rules
(all of them without names) active, each with the options and aliases detekt's default config gives it."""
import sys, re
default, rules = sys.argv[1], sys.argv[2]
want = set(sys.argv[3:])
sets = {}
for line in open(rules):
    s, r = line.split()
    if s in ('ruleauthors', 'libraries'): continue
    if not want or r in want: sets.setdefault(s, []).append(r)
# The default config: rule sets at column 0, rules at 2, options deeper.
blocks, cur_set, cur_rule = {}, None, None
for line in open(default):
    if re.match(r'^[a-z-]+:', line): cur_set, cur_rule = line.split(':')[0], None; continue
    m = re.match(r'^  ([A-Za-z0-9]+):\s*$', line)
    if m: cur_rule = m.group(1); blocks[(cur_set, cur_rule)] = []; continue
    if cur_rule and (line.startswith('    ') or not line.strip()): blocks[(cur_set, cur_rule)].append(line.rstrip('\n'))
for s in sorted(sets):
    print(f'{s}:')
    for r in sets[s]:
        print(f'  {r}:\n    active: true')
        for l in blocks.get((s, r), []):
            if l.strip() and not l.strip().startswith('active:'): print(l)
