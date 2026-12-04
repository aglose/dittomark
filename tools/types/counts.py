#!/usr/bin/env python3
# usage: counts.py report.xml... : findings per rule in detekt checkstyle reports, side by side
import re, sys, collections
cols = []
for p in sys.argv[1:]:
    c = collections.Counter(re.findall(r'source="detekt\.([A-Za-z0-9]+)"', open(p).read()))
    cols.append(c)
rules = sorted(set().union(*cols), key=lambda r: -sum(c[r] for c in cols))
for r in rules:
    print(f"{r:45s}" + "".join(f"{c[r]:7d}" for c in cols))
print(f"{'total':45s}" + "".join(f"{sum(c.values()):7d}" for c in cols), f"; {len(rules)} rules fire")
