import os
"""Compile each admitted corpus module against detekt-cli (alpha.7, else alpha.5; 1.23.8 for 1.x) into plugin jars.
usage: build_modules.py [2.x|1.x] [key-or-repo ...]
Writes work/<key>/{plugin-<v>.jar,build.json}.
A module that does not compile whole is "pruned": files with errors and every provider are dropped, an
AutoService stub is added, and a generated provider registers the admitted rules (same set and rule ids)."""
import json, os, subprocess, sys, shutil, re

D = os.environ.get('GL_DIFF_DIR', os.path.join(os.getcwd(), 'diff2'))
C = os.path.expanduser('~/scratch/detekt-custom-corpus')
J = os.environ.get('GL_DETEKT_JARS', '/tmp/greenlight-triage/detekt-baseline/jars')
JDK = os.path.expanduser('~/.gradle/jdks/eclipse_adoptium-21-aarch64-os_x.2/jdk-21.0.6+7/Contents/Home')
KOTLINC = '/opt/homebrew/bin/kotlinc'
api = sys.argv[1] if len(sys.argv) > 1 else '2.x'
only = sys.argv[2:]

adm = json.load(open(D + '/admitted.json'))
mods = {}
for x in adm:
    if x['api'] != api: continue
    mods.setdefault((x['repo'], x['source']), []).append(x)

def key(repo, src):
    return (repo + '--' + src).replace('/', '_')

def run(cmd, **kw):
    return subprocess.run(cmd, capture_output=True, text=True, **kw)

versions = ['2.0.0-alpha.7', '2.0.0-alpha.5'] if api == '2.x' else ['1.23.8']

def kt_files(roots):
    fs = []
    for r in roots:
        for dp, _, names in os.walk(r):
            fs += [os.path.join(dp, f) for f in names if f.endswith('.kt')]
    return sorted(fs)

def compile_once(v, files, cls, out, extra=()):
    jar = f'{J}/detekt-cli-{v}-all.jar'
    shutil.rmtree(cls, ignore_errors=True); os.makedirs(cls)
    open(out + '/sources.list', 'w').write('\n'.join(files) + '\n')
    r = run([KOTLINC, '-jvm-target', '17', '-Xskip-metadata-version-check', '-no-stdlib', '-no-reflect', *extra, '-cp', jar, '-d', cls, '@' + out + '/sources.list'])
    if r.returncode == 0: return True, ''
    err = r.stderr
    shutil.rmtree(cls, ignore_errors=True); os.makedirs(cls)
    r2 = run([JDK + '/bin/java', '-cp', jar, 'org.jetbrains.kotlin.cli.jvm.K2JVMCompiler', '-no-stdlib', '-no-reflect', '-jvm-target', '17', *extra, '-cp', jar, '-d', cls, '@' + out + '/sources.list'])
    return r2.returncode == 0, err + '\n---embedded---\n' + r2.stderr

STUB = 'package com.google.auto.service\nannotation class AutoService(vararg val value: kotlin.reflect.KClass<*>)\n'

def provider_src(rules, repo, ver):
    bysets = {}
    for r in rules: bysets.setdefault(r['set'], []).append(r)
    body = ['package glprune', 'import dev.detekt.api.*', '']
    for i, (sid, rs) in enumerate(sorted(bysets.items())):
        ents = []
        for r in rs:
            pk = re.search(r'^package\s+([\w.]+)', open(f'{C}/{repo}/{r["file"]}').read(), re.M)
            fq = (pk.group(1) + '.' if pk else '') + r['cls']
            ents.append(f'RuleName("{r["id"]}") to {{ c: Config -> {fq}(c) }}')
        body.append(f'class PrunedProvider{i} : RuleSetProvider {{\n  override val ruleSetId = RuleSetId("{sid}")\n  override fun instance() = RuleSet(ruleSetId, mapOf(\n    ' + ',\n    '.join(ents) + '))\n}\n')
    return '\n'.join(body), len(bysets)

for (repo, src), rules in sorted(mods.items()):
    k = key(repo, src)
    if only and k not in only and repo not in only: continue
    mdir = f'{C}/{repo}/{src}'
    out = f'{D}/work/{k}'
    os.makedirs(out, exist_ok=True)
    roots = [p for p in (mdir + '/src/main/kotlin', mdir + '/src/main/java', mdir + '/main/kotlin', mdir + '/main/java') if os.path.isdir(p)]
    if not roots: roots = [mdir]
    files = [f for f in kt_files(roots) if '/test/' not in f[len(mdir):] and '/tst/' not in f[len(mdir):]]
    resdirs = [p for p in (mdir + '/src/main/resources', mdir + '/main/resources', mdir + '/resources') if os.path.isdir(p)]
    res = None
    tried = set()
    for v in versions + versions:
        full_pass = versions.index(v) is not None and (v, 'f') not in tried
        tried.add((v, 'f')) if full_pass else None
        cls = out + '/classes-' + v
        ok, err = compile_once(v, files, cls, out) if full_pass else (False, 'skipped')
        mode = 'full'
        pruned = []
        if not ok and full_pass:
            open(out + f'/compile-{v}.err', 'w').write(err)
            continue
        if not ok:
            os.makedirs(out + '/gen', exist_ok=True)
            open(out + '/gen/AutoServiceStub.kt', 'w').write(STUB)
            keep = list(files)
            nsets = 0
            for rnd in range(8):
                cur = [f for f in keep if not re.search(r'\bRuleSetProvider\b', open(f).read())]
                cur.append(out + '/gen/AutoServiceStub.kt')
                text, nsets = provider_src(rules, repo, v)
                open(out + '/gen/PrunedProvider.kt', 'w').write(text)
                cur.append(out + '/gen/PrunedProvider.kt')
                ok, err2 = compile_once(v, cur, cls, out)
                if ok: break
                bad = set(re.findall(r'^(/[^:\n]+\.kt):\d+:\d+: error', err2, re.M))
                bad -= {out + '/gen/AutoServiceStub.kt', out + '/gen/PrunedProvider.kt'}
                adm_files = {f'{C}/{repo}/{r["file"]}' for r in rules}
                if not bad or (bad & adm_files):
                    open(out + f'/compile-pruned-{v}.err', 'w').write(err2)
                    break
                pruned += sorted(bad)
                keep = [f for f in keep if f not in bad]
            if not ok: continue
            mode = 'pruned'
            os.makedirs(cls + '/META-INF/services', exist_ok=True)
            svc = 'dev.detekt.api.RuleSetProvider' if api == '2.x' else 'io.gitlab.arturbosch.detekt.api.RuleSetProvider'
            open(cls + '/META-INF/services/' + svc, 'w').write('\n'.join(f'glprune.PrunedProvider{i}' for i in range(nsets)) + '\n')
        else:
            for rd in resdirs:
                subprocess.run(['cp', '-R', rd + '/.', cls + '/'])
                break
        jarp = out + f'/plugin-{v}.jar'
        if os.path.exists(jarp): os.remove(jarp)
        run([JDK + '/bin/jar', 'cf', jarp, '-C', cls, '.'])
        res = dict(version=v, jar=jarp, mode=mode, pruned=[p.replace(mdir + '/', '') for p in pruned])
        break
    json.dump(dict(repo=repo, source=src, build=res, rules=rules), open(out + '/build.json', 'w'), indent=1)
    print(k, res and (res['version'], res['mode'], len(res['pruned'])) or 'COMPILE FAILED', flush=True)
