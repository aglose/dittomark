import os
"""Each module's own test snippets as files (tools/types/mkfixture.py's extraction, over every test file).
usage: mksnippets.py  -> inputs/snippets/<key>/<TestName>/CaseNN.kt"""
import json, os, re, sys, textwrap, glob, shutil

D = os.environ.get('GL_DIFF_DIR', os.path.join(os.getcwd(), 'diff2'))
C = os.path.expanduser('~/scratch/detekt-custom-corpus')

def extract(src, out):
    os.makedirs(out, exist_ok=True)
    n = 0
    for m in re.finditer(r'"""(.*?)"""(?:\s*\.trimIndent\(\))?', src, re.S):
        code = textwrap.dedent(m.group(1)).strip('\n')
        if not code.strip() or '${' in code:
            continue
        n += 1
        code = code.replace('${"$"}', '$')
        if not re.match(r'\s*(@file:[^\n]*\n\s*)*package\s', code):
            lines = code.split('\n')
            i = 0
            while i < len(lines) and lines[i].startswith('@file:'):
                i += 1
            lines.insert(i, f'package c{n}\n')
            code = '\n'.join(lines)
        open(os.path.join(out, f'Case{n:02d}.kt'), 'w').write(code + '\n')
    return n

for b in sorted(glob.glob(D + '/work/*/build.json')):
    j = json.load(open(b))
    k = os.path.basename(os.path.dirname(b))
    mdir = f'{C}/{j["repo"]}/{j["source"]}'
    out = f'{D}/inputs/snippets/{k}'
    shutil.rmtree(out, ignore_errors=True)
    total = 0
    tests = []
    for dp, _, fs in os.walk(mdir):
        if '/test/' in dp + '/' or dp.endswith('/test') or '/tst/' in dp + '/':
            tests += [os.path.join(dp, f) for f in fs if f.endswith('.kt')]
    for t in sorted(tests):
        total += extract(open(t).read(), os.path.join(out, os.path.basename(t)[:-3]))
    print(k, len(tests), 'test files', total, 'snippets')
