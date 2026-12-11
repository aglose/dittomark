#!/usr/bin/env python3
"""Writes src/rules/lint/d8_backports.txt: the methods D8 backports, as lint knows them.

usage: tools/lint/d8-backports.py DesugaredMethodLookup.kt > src/rules/lint/d8_backports.txt

The source is lint-checks' com/android/tools/lint/checks/DesugaredMethodLookup.kt, of the lint
version docs/PORTING-LINT.md names: its `defaultDesugaredMethods` (the output of R8's
BackportedMethodList). Each row is `owner#name(parameters)`: class names with dots (a nested
class's `$` too), JVM parameter descriptors, no return type; sorted, one a line. Fields are left
out (greenlight's field check has no use for them).
"""
import re
import sys

src = open(sys.argv[1]).read()
start = src.index("val defaultDesugaredMethods =")
end = src.index(")\n\n", src.index("sun/misc/Unsafe#compareAndSwapObject"))
rows = set()
for m in re.finditer(r'"((?:[^"\\]|\\.)*)"', src[start:end]):
    s = m.group(1).replace("\\$", "$")
    if "(" not in s:
        continue
    s = s[: s.rindex(")") + 1]
    rows.add(s.replace("/", ".").replace("$", "."))
for r in sorted(rows):
    print(r)
