#!/usr/bin/env python3
"""Per module: each triple-quoted snippet of the module's own tests -> a file (tools/types/mkfixture.py)."""
import os, subprocess, sys, shutil
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import modules, D, C, REPO
MK = REPO + "/tools/types/mkfixture.py"
for m in modules():
    moddir = f"{C}/{m['repo']}/{m['dir']}"
    out = f"{D}/snips/{m['name']}"
    shutil.rmtree(out, ignore_errors=True)
    specs = []
    for dp, dn, fn in os.walk(moddir):
        if "/src/main" in dp + "/" and "/test" not in dp:
            continue
        if "/test" in dp + "/" or "/androidTest" in dp:
            specs += [dp + "/" + f for f in fn if f.endswith(".kt")]
    total = 0
    for s in sorted(specs):
        rel = os.path.relpath(s, moddir).replace("/", "_")[:-3]
        o = f"{out}/{rel}"
        r = subprocess.run(["python3", "-I", MK, "X", "X", s, o], capture_output=True, text=True)
        n = int(r.stdout.split()[0]) if r.stdout.strip() else 0
        total += n
        if os.path.exists(o + "/config.yml"):
            os.remove(o + "/config.yml")
        if n == 0:
            shutil.rmtree(o, ignore_errors=True)
    print(m["name"], len(specs), "test files", total, "snippets")
