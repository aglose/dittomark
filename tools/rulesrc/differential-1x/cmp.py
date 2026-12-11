#!/usr/bin/env python3
"""cmp.py [NAME...]: greenlight vs detekt 1.23.8 per module and input (trees, snips): findings both,
missed and EXTRA (an EXTRA is a release blocker), why each miss (the 1.x view skips the file: lists
from `v1_skips_in_a_tree`, GL_DIFF_WORK/{all,snips}-v1-skips.txt), and the baseline import."""
import os, sys, subprocess, json, re, collections
import xml.etree.ElementTree as ET
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import modules, D, C, W, GL, TREES

def toml(m, root):
    p = f"{W}/{m['name']}/greenlight.toml"
    ex = f"{W}/{m['name']}/excludes.txt"
    exl = open(ex).read().split(",") if os.path.exists(ex) and root == D + "/trees" else []
    exs = ", ".join('"' + g + '"' for g in exl)
    open(p, "w").write(f'exclude = [{exs}]\n\n[detekt]\nconfig = "{W}/{m["name"]}/detekt.yml"\nbuild-upon-default-config = false\nrule-sources = ["{C}/{m["repo"]}/{m["dir"]}"]\n')
    return p

def read_detekt(path):
    """Raw parse (keeps newlines in attribute values as detekt wrote them)."""
    import html
    out = collections.Counter()
    text = open(path, encoding="utf-8").read()
    for fm in re.finditer(r'<file name="([^"]*)">(.*?)</file>', text, re.S):
        name = html.unescape(fm.group(1))
        for em in re.finditer(r'<error line="(\d+)" column="(\d+)" severity="(\w+)" message="(.*?)" source="([^"]*)" />', fm.group(2), re.S):
            rule = em.group(5).split(".")[-1]
            out[(name, int(em.group(1)), int(em.group(2)), rule, html.unescape(em.group(4)))] += 1
    return out

def run_gl(m, root, tag):
    only = open(f"{W}/{m['name']}/only").read()
    cfg = toml(m, root)
    r = subprocess.run([GL, "check", root, "--config", cfg, "--only", only, "--no-baseline", "--format", "json", "--exit-zero", "--root", root], capture_output=True, text=True)
    open(f"{W}/{m['name']}/{tag}.gl.err", "w").write(r.stderr)
    open(f"{W}/{m['name']}/{tag}.gl.json", "w").write(r.stdout)
    if r.returncode not in (0, 1):
        return None, r.stderr
    data = json.loads(r.stdout or "[]")
    out = collections.Counter()
    for x in data:
        # detekt 1.x's XML report trims the message (a class named `\u2028code` is reported as "code: ..."; the sarif and txt
        # reports keep the leading white space), so greenlight's message gets the same treatment before the comparison
        out[(x["file"], x["line"], x["col"], x["rule"], x["message"].lstrip())] += 1
    return out, r.stderr

def baseline_check(m, root, tag):
    bl = f"{W}/{m['name']}/{tag}.detekt-baseline.xml"
    if not os.path.exists(bl):
        return None
    cfg = f"{W}/{m['name']}/greenlight.toml"
    only = open(f"{W}/{m['name']}/only").read()
    r = subprocess.run([GL, "baseline", root, "--config", cfg, "--only", only, "--baseline", f"{W}/{m['name']}/{tag}.gl-baseline.txt", "--import", bl], capture_output=True, text=True)
    mm = re.search(r"entries read (\d+), matched (\d+) \(holding (\d+) findings\), kept for rules that do not run (\d+), matched nothing (\d+)", r.stdout + r.stderr)
    return mm.groups() if mm else (r.stdout + r.stderr)[-200:]

def skips():
    d = {}
    for f in (D + "/all-v1-skips.txt", D + "/snips-v1-skips.txt"):
        if os.path.exists(f):
            for l in open(f):
                p, _, why = l.rstrip("\n").partition("\t")
                d[p] = why
    return d

def main():
    names = sys.argv[1:]
    SK = skips()
    tags = os.environ.get("TAGS", "trees,snips").split(",")
    # SUB=NAME: run over trees/NAME only (a slow module), against detekt's findings there.
    SUB = os.environ.get("SUB", "")
    SUBP = "/" + SUB if SUB else ""
    for m in modules():
        if names and m["name"] not in names and m["repo"] not in names:
            continue
        for tag in tags:
            root = D + "/trees" + SUBP if tag == "trees" else f"{D}/snips/{m['name']}"
            dx = f"{W}/{m['name']}/{tag}.detekt.xml"
            if not os.path.exists(dx) or not os.path.isdir(root):
                continue
            det = read_detekt(dx)
            if SUB and tag == "trees":
                det = collections.Counter({(k[0][len(SUB) + 1:],) + k[1:]: v for k, v in det.items() if k[0].startswith(SUB + "/")})
            gl, err = run_gl(m, root, tag)
            if gl is None:
                print(m["name"], tag, "GREENLIGHT FAILED", err[-300:])
                continue
            both = sum((det & gl).values())
            missed = det - gl
            extra = gl - det
            warn = [l for l in err.splitlines() if "warning" in l.lower() or "stopp" in l.lower()]
            line = f"{m['name']:48} {tag:6} detekt {sum(det.values()):6} greenlight {sum(gl.values()):6} both {both:6} missed {sum(missed.values()):5} EXTRA {sum(extra.values()):4}"
            print(line)
            for w in warn[:4]:
                print("    warn:", w[:300])
            for k in list(extra)[:10]:
                print("    EXTRA", k)
            if missed:
                per = collections.Counter(k[3] for k in missed.elements())
                print("    missed by rule:", dict(per))
                why = collections.Counter()
                unexplained = []
                for k in missed.elements():
                    w = SK.get(root + "/" + k[0])
                    if w is None and "/build/" in k[0]:
                        w = "build-dir (greenlight default exclude)"
                    why[w or "UNEXPLAINED"] += 1
                    if w is None:
                        unexplained.append(k)
                print("    missed because:", dict(why))
                for k in unexplained[:8]:
                    print("    UNEXPLAINED MISS", k)
            b = baseline_check(m, root, tag)
            print("    baseline (read, matched, holding, kept, matched-nothing):", b)

main()
