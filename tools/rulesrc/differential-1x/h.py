#!/usr/bin/env python3
"""h.py compile|config|detekt|all [NAME...]: compile each module with 1.23.8 (its embedded compiler, else
kotlinc 2.2), write its config (every admitted rule on, default options) and run real detekt 1.23.8
with only that module over the trees and its snippets, as an XML report and a baseline."""
import os, sys, subprocess, glob, shutil, json, re, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import modules, D, C, W, TREES, sh, jdk, kotlinc, detekt_jar

J = detekt_jar("1.23.8")
JAVA, JARBIN = jdk()
KOTLINC = kotlinc()

def kt_sources(moddir):
    roots = [moddir + "/src/main/kotlin", moddir + "/src/main/java", moddir + "/main/kotlin"]
    roots = [r for r in roots if os.path.isdir(r)]
    if roots:
        return roots
    files = []
    for dp, dn, fn in os.walk(moddir):
        if any(p in dp for p in ("/src/test", "/src/androidTest", "/build/", "/test/")):
            continue
        files += [dp + "/" + f for f in fn if f.endswith(".kt")]
    return sorted(files)

def compile_module(m):
    out = f"{W}/{m['name']}"
    os.makedirs(out, exist_ok=True)
    moddir = f"{C}/{m['repo']}/{m['dir']}"
    srcs = kt_sources(moddir)
    cls = out + "/classes"
    shutil.rmtree(cls, ignore_errors=True)
    os.makedirs(cls)
    how = "embedded"
    r = sh([JAVA, "-cp", J, "org.jetbrains.kotlin.cli.jvm.K2JVMCompiler", "-no-stdlib", "-no-reflect", "-jvm-target", "17", "-cp", J, "-d", cls] + srcs)
    if r.returncode != 0:
        how = "kotlinc-2.2"
        shutil.rmtree(cls, ignore_errors=True)
        os.makedirs(cls)
        r2 = sh([KOTLINC, "-jvm-target", "17", "-no-stdlib", "-no-reflect", "-cp", J, "-d", cls] + srcs)
        if r2.returncode != 0:
            open(out + "/compile.err", "w").write(r.stderr + "\n----\n" + r2.stderr)
            print(m["name"], "COMPILE FAILED", (r2.stderr or r2.stdout)[-300:])
            return False
    res = None
    for c in (moddir + "/src/main/resources", moddir + "/main/resources", moddir + "/resources"):
        if os.path.isdir(c):
            res = c
            break
    if res:
        sh(["cp", "-R", res + "/.", cls + "/"])
    jar = out + "/plugin.jar"
    if os.path.exists(jar):
        os.remove(jar)
    r = sh([JARBIN, "cf", jar, "-C", cls, "."])
    svc = glob.glob(cls + "/META-INF/services/*")
    open(out + "/how", "w").write(how)
    print(m["name"], "compiled", how, "services:", [os.path.basename(s) for s in svc])
    return True

def write_config(m):
    out = f"{W}/{m['name']}"
    sets = {}
    for s, i in m["rules"]:
        sets.setdefault(s, []).append(i)
    with open(out + "/detekt.yml", "w") as f:
        for s, ids in sets.items():
            f.write(f"{s}:\n  active: true\n")
            for i in ids:
                f.write(f"  {i}:\n    active: true\n")
    open(out + "/only", "w").write(",".join(i for _, i in m["rules"]))

def run_detekt(m, inp, tag, base=None):
    out = f"{W}/{m['name']}"
    base = base or inp
    rep = f"{out}/{tag}.detekt.xml"
    bl = f"{out}/{tag}.detekt-baseline.xml"
    for p in (rep, bl):
        if os.path.exists(p):
            os.remove(p)
    args = [JAVA, "-Xmx8g", "-jar", J, "--plugins", out + "/plugin.jar", "--disable-default-rulesets", "--config", out + "/detekt.yml", "--input", inp, "--base-path", base, "--parallel"]
    ex = f"{out}/excludes.txt"
    if os.path.exists(ex) and base == TREES:
        args += ["--excludes", open(ex).read()]
    t = time.time()
    r = sh(args + ["--report", f"xml:{rep}"])
    dt = time.time() - t
    log = r.stdout + r.stderr
    open(f"{out}/{tag}.detekt.log", "w").write(log)
    if r.returncode not in (0, 2) or not os.path.exists(rep):
        print(m["name"], tag, "DETEKT FAILED rc", r.returncode, log[-400:])
        return False
    n = open(rep).read().count("<error ")
    r = sh(args + ["--create-baseline", "--baseline", bl])
    print(m["name"], tag, f"detekt {n} findings {dt:.0f}s")
    return True

def main():
    cmd = sys.argv[1]
    names = sys.argv[2:]
    ms = [m for m in modules() if not names or m["name"] in names or m["repo"] in names]
    os.makedirs(W, exist_ok=True)
    for m in ms:
        if cmd in ("compile", "all"):
            if not compile_module(m):
                continue
        if cmd in ("config", "compile", "all"):
            write_config(m)
        if cmd in ("detekt", "all"):
            run_detekt(m, TREES, "trees")
            sn = f"{D}/snips/{m['name']}"
            if os.path.isdir(sn):
                run_detekt(m, sn, "snips")

main()
