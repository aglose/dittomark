#!/usr/bin/env python3
"""usage: mkfixture.py <RuleId> <ruleset> <Spec.kt> <fixture dir>
Each `\"\"\"...\"\"\".trimIndent()` of detekt's spec becomes CaseNN.kt in its own package."""
import re, sys, os, textwrap
rule, ruleset, spec, out = sys.argv[1:5]
src = open(spec).read()
os.makedirs(out, exist_ok=True)
n = 0
for m in re.finditer(r'"""(.*?)"""(?:\s*\.trimIndent\(\))?', src, re.S):
    code = textwrap.dedent(m.group(1)).strip('\n')
    if not code.strip() or '${' in code:
        continue
    n += 1
    # A `$` the spec escaped for Kotlin's own templates.
    code = code.replace('${"$"}', '$')
    if not re.match(r'\s*(@file:[^\n]*\n\s*)*package\s', code):
        lines = code.split('\n')
        i = 0
        while i < len(lines) and lines[i].startswith('@file:'):
            i += 1
        lines.insert(i, f'package c{n}\n')
        code = '\n'.join(lines)
    open(os.path.join(out, f'Case{n:02d}.kt'), 'w').write(code + '\n')
cfg = os.path.join(out, 'config.yml')
if not os.path.exists(cfg):
    # Add the rule's `aliases` from detekt's default configuration by hand: detekt takes them from
    # the configuration, and without them `@Suppress("<alias>")` suppresses nothing.
    open(cfg, 'w').write(f'{ruleset}:\n  {rule}:\n    active: true\n')
print(n, 'cases')
