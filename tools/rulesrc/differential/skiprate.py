"""How many files of an input does the PSI view skip (source rules do not run on them)? usage: skiprate.py DIR"""
import os, subprocess, sys, re
from collections import Counter
G = os.environ.get('GL_BIN', os.path.join(os.environ.get('GL_REPO', os.getcwd()), 'target/release/greenlight'))
root = sys.argv[1]
files = [os.path.join(dp, f) for dp, _, fs in os.walk(root) for f in fs if f.endswith(('.kt', '.kts'))]
files.sort()
# one parse-check run over everything gives the syntax-error count; the dump run tells the view skips
r = subprocess.run([G, 'parse-check', root], capture_output=True, text=True)
syn = set(re.findall(r'^(\S+\.kts?):\d+:\d+: \d+ errors', r.stdout, re.M))
c = Counter()
for f in files:
    if f in syn or os.path.relpath(f) in syn:
        c['syntax error'] += 1
        continue
    d = subprocess.run([G, 'dump', '--psi-members', f], capture_output=True, text=True)
    if 'source rules skip it' in d.stdout + d.stderr:
        c['view skipped'] += 1
    else:
        c['ok'] += 1
print(root, len(files), dict(c))
