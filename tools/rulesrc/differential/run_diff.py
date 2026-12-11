import os
"""Differential run: real detekt (module's plugin jar, only its admitted rules on) against greenlight
(--rule-sources, --only those ids) on the same inputs.
usage: run_diff.py [--api 2.x|1.x] [--inputs a,b,..] [--skip-detekt-if-cached] [module-key-substring ...]
Results: results/<key>/<input>.json, results/summary.json"""
import json, os, subprocess, sys, time, glob, re
import xml.etree.ElementTree as ET
from collections import Counter

D = os.environ.get('GL_DIFF_DIR', os.path.join(os.getcwd(), 'diff2'))
C = os.path.expanduser('~/scratch/detekt-custom-corpus')
J = os.environ.get('GL_DETEKT_JARS', '/tmp/greenlight-triage/detekt-baseline/jars')
JDK = os.path.expanduser('~/.gradle/jdks/eclipse_adoptium-21-aarch64-os_x.2/jdk-21.0.6+7/Contents/Home')
G = os.environ.get('GL_BIN', os.path.join(os.environ.get('GL_REPO', os.getcwd()), 'target/release/greenlight'))

args = sys.argv[1:]
api = '2.x'
want_inputs = None
cached = False
subs = []
while args:
    a = args.pop(0)
    if a == '--api': api = args.pop(0)
    elif a == '--inputs': want_inputs = args.pop(0).split(',')
    elif a == '--cached': cached = True
    else: subs.append(a)

def run(cmd, **kw):
    t = time.time()
    r = subprocess.run(cmd, capture_output=True, text=True, **kw)
    return r, time.time() - t

def read_detekt(xml, ):
    out = []
    try:
        root = ET.parse(xml).getroot()
    except Exception:
        return out
    for f in root.iter('file'):
        for e in f.iter('error'):
            out.append((f.get('name'), int(e.get('line')), int(e.get('column')), e.get('source').split('.', 1)[-1] if e.get('source').startswith('detekt.') else e.get('source'), e.get('message'), e.get('severity')))
    return out

def read_gl(text):
    out = []
    try:
        j = json.loads(text)
    except Exception:
        return None
    for x in j:
        # the real report is read back through an XML parser, which turns each raw newline/tab in an attribute into a space
        msg = x['message'].replace('\r\n', ' ').replace('\n', ' ').replace('\r', ' ').replace('\t', ' ')
        out.append((x['file'], x['line'], x['col'], x['rule'], msg, x['severity']))
    return out

def cfg_yaml(rules):
    sets = {}
    for r in rules: sets.setdefault(r['set'], []).append(r['id'])
    s = ''
    for sid, ids in sets.items():
        s += f'{sid}:\n' + ('  active: true\n' if api == '1.x' else '')
        for i in ids: s += f'  {i}:\n    active: true\n'
    return s

os.makedirs(D + '/results', exist_ok=True)
summary = {}
for b in sorted(glob.glob(D + '/work/*/build.json')):
    j = json.load(open(b))
    k = os.path.basename(os.path.dirname(b))
    if j['rules'][0]['api'] != api: continue
    if subs and not any(s in k for s in subs): continue
    if not j['build']:
        summary[k] = dict(error='did not compile')
        continue
    ver = j['build']['version']
    djar = f'{J}/detekt-cli-{ver}-all.jar' if api == '2.x' else f'{J}/detekt-cli-1.23.8-all.jar'
    wd = f'{D}/work/{k}'
    open(wd + '/detekt.yml', 'w').write(cfg_yaml(j['rules']))
    toml = ''
    if api == '2.x': toml = f'[detekt]\nconfig-version = "{ver}"\n'
    open(wd + '/greenlight.toml', 'w').write(toml)
    ids = ','.join(r['id'] for r in j['rules'])
    mdir = f'{C}/{j["repo"]}/{j["source"]}'
    inputs = [('elementx', D + '/inputs/elementx'), ('fixtures', D + '/inputs/fixtures'), ('local', D + '/inputs/local'),
              ('snippets', D + '/inputs/snippets/' + k), ('snippets-all', D + '/inputs/snippets-all')]
    summary[k] = {}
    for name, d in inputs:
        if want_inputs and name not in want_inputs: continue
        if not os.path.isdir(d) or not any(f.endswith(('.kt', '.kts')) for _, _, fs in os.walk(d) for f in fs):
            continue
        rd = f'{D}/results/{k}'
        os.makedirs(rd, exist_ok=True)
        xml = f'{rd}/{name}.detekt.xml'
        bl = f'{rd}/{name}.detekt-baseline.xml'
        if not (cached and os.path.exists(xml)):
            for p in (xml, bl):
                if os.path.exists(p): os.remove(p)
            cmd = [JDK + '/bin/java', '-Xmx6g', '-jar', djar, '--plugins', j['build']['jar'], '--disable-default-rulesets',
                   '--config', wd + '/detekt.yml', '--input', d, '--base-path', d, '--report', f'checkstyle:{xml}' if api == '2.x' else f'xml:{xml}',
                   ]
            crashed = []
            tdet = 0.0
            for attempt in range(200):
                c = cmd
                r, t1 = run(c)
                tdet += t1
                rc_det = r.returncode
                open(f'{rd}/{name}.detekt.log', 'w').write(r.stdout + r.stderr)
                if rc_det in (0, 2): break
                m = re.search(r'Analyzing (.*?) led to an exception', r.stdout + r.stderr)
                if not m or not os.path.exists(m.group(1)): break
                # real detekt fails the whole run on this file: set it aside (inputs/_crashed) for both tools
                rel = os.path.relpath(m.group(1), d)
                dest = os.path.join(D, 'inputs', '_crashed', name, rel)
                os.makedirs(os.path.dirname(dest), exist_ok=True)
                os.rename(m.group(1), dest)
                crashed.append(rel)
                log = D + '/inputs/_crashed.json'
                allc = json.load(open(log)) if os.path.exists(log) else {}
                allc.setdefault(name, {})[rel] = open(rd + f'/{name}.detekt.log').read().split('\n')[2:3]
                json.dump(allc, open(log, 'w'), indent=1)
            glob_excl = crashed
            json.dump(crashed, open(f'{rd}/{name}.crashed.json', 'w'))
            if rc_det in (0, 2) and read_detekt(xml):
                cmd2 = c[:c.index('--report')] + ['--create-baseline', '--baseline', bl]
                r2, _ = run(cmd2)
                open(f'{rd}/{name}.detekt-baseline.log', 'w').write(r2.stdout + r2.stderr)
        else:
            tdet, rc_det = 0.0, None
            crashed = json.load(open(f'{rd}/{name}.crashed.json')) if os.path.exists(f'{rd}/{name}.crashed.json') else []
        real = read_detekt(xml)
        if real:
            # a cached report may name a file set aside as a crash since (it is no input of this run)
            real = [x for x in real if os.path.exists(os.path.join(d, x[0]))]
        gcmd = [G, 'check', d, '--config', wd + '/greenlight.toml', '--rule-sources', mdir, '--detekt-config', wd + '/detekt.yml',
                '--only', ids, '--no-baseline', '--format', 'json', '--exit-zero', '--stats']
        r, tgl = run(gcmd)
        gl = read_gl(r.stdout)
        open(f'{rd}/{name}.gl.log', 'w').write(r.stderr)
        res = dict(input=name, files=sum(1 for _, _, fs in os.walk(d) for f in fs if f.endswith(('.kt', '.kts'))),
                   t_detekt=round(tdet, 2), t_greenlight=round(tgl, 2), rc_detekt=rc_det, rc_gl=r.returncode, detekt_crash_excluded=crashed)
        if gl is None:
            res['error'] = 'greenlight output unreadable: ' + r.stderr[-500:]
            summary[k][name] = res
            continue
        rc, gc = Counter((x[0], x[1], x[2], x[3], x[4]) for x in real), Counter((x[0], x[1], x[2], x[3], x[4]) for x in gl)
        extra = gc - rc
        missed = rc - gc
        sev = sum(1 for x in real if (x[0], x[1], x[2], x[3], x[4]) in gc and not any(y[:5] == x[:5] and y[5] == x[5] for y in gl))
        res.update(real=len(real), greenlight=len(gl), both=sum((rc & gc).values()), extra=sum(extra.values()), missed=sum(missed.values()), severity_diff=sev,
                   extra_list=[list(x) for x in extra][:200], missed_list=[list(x) for x in missed][:200],
                   by_rule_real=dict(Counter(x[3] for x in real)), by_rule_gl=dict(Counter(x[3] for x in gl)), missed_by_rule=dict(Counter(x[3] for x in missed.elements())), extra_by_rule=dict(Counter(x[3] for x in extra.elements())), missed_by_file=dict(Counter((x[0], x[3]) and x[0] + '|' + x[3] for x in missed.elements())))
        # baseline signatures: every entry of detekt's baseline is matched by a greenlight finding
        if os.path.exists(bl):
            n_ids = len(re.findall(r'<ID>', open(bl).read()))
            outb = f'{rd}/{name}.gl-import.txt'
            bcmd = [G, 'baseline', d, '--config', wd + '/greenlight.toml', '--rule-sources', mdir, '--detekt-config', wd + '/detekt.yml',
                    '--only', ids, '--import', bl, '--baseline', f'{rd}/{name}.gl-baseline.txt']
            rb, _ = run(bcmd)
            open(outb, 'w').write(rb.stdout + rb.stderr)
            m = re.search(r'entries read (\d+), matched (\d+).*?matched nothing (\d+)', rb.stdout + rb.stderr)
            res['baseline'] = dict(entries=n_ids, read=int(m.group(1)), matched=int(m.group(2)), unmatched=int(m.group(3))) if m else dict(entries=n_ids, error=(rb.stdout + rb.stderr)[-300:])
        else:
            res['baseline'] = dict(entries=0)
        json.dump(res, open(f'{rd}/{name}.json', 'w'), indent=1)
        summary[k][name] = {x: res.get(x) for x in ('files', 'real', 'greenlight', 'both', 'extra', 'missed', 'severity_diff', 't_detekt', 't_greenlight', 'baseline', 'error')}
        print(k, name, summary[k][name], flush=True)
json.dump(summary, open(D + '/results/summary-%s.json' % api, 'w'), indent=1)
