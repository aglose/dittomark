#!/usr/bin/env python3
"""Shared configuration of the 1.x differential harness (see tools/rulesrc/DIFFERENTIAL-1X.md).

Everything is under GL_DIFF_WORK (default target/differential-1x of the repository):
  json/    `greenlight rules --sources --json` of every corpus module, all rules switched on
  trees/   the Kotlin trees the modules run over (mktrees.sh)
  snips/   each module's own test snippets (snips.py)
  work/    per module: plugin.jar, detekt.yml, only, the detekt and greenlight outputs

Environment:
  GL_CORPUS     the custom-rule corpus (default ~/scratch/detekt-custom-corpus; read only)
  GL_BIN        the greenlight binary (default target/release/greenlight)
  GL_DIFF_WORK  the scratch directory
  JAVA_HOME     a JDK 21 (as tools/rulesrc/env.sh); KOTLINC a kotlinc 2.2 (modules that need it)
"""
import collections, glob, json, os, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(os.path.dirname(HERE)))
C = os.path.expanduser(os.environ.get("GL_CORPUS", "~/scratch/detekt-custom-corpus"))
D = os.environ.get("GL_DIFF_WORK", REPO + "/target/differential-1x")
GL = os.environ.get("GL_BIN", REPO + "/target/release/greenlight")
W = D + "/work"
TREES = D + "/trees"


def sh(cmd, **kw):
    return subprocess.run(cmd, capture_output=True, text=True, **kw)


def jdk():
    jh = os.environ.get("JAVA_HOME") or os.path.expanduser("~/.gradle/jdks/eclipse_adoptium-21-aarch64-os_x.2/jdk-21.0.6+7/Contents/Home")
    return jh + "/bin/java", jh + "/bin/jar"


def kotlinc():
    k = os.environ.get("KOTLINC")
    if k:
        return k
    r = sh(["sh", "-c", "command -v kotlinc"])
    return r.stdout.strip() or "/opt/homebrew/bin/kotlinc"


def detekt_jar(version="1.23.8"):
    """The pinned, checksum-verified detekt-cli jar (tools/rulesrc/fetch.sh)."""
    r = sh(["sh", REPO + "/tools/rulesrc/fetch.sh", version])
    if r.returncode:
        sys.exit(r.stderr)
    return r.stdout.strip().splitlines()[-1]


def refresh_json(only=()):
    """Lists every corpus module's rules, then again with all of them switched on (the `.on.json`
    says which `runs`), for every repository whose SOURCE.txt names module directories."""
    os.makedirs(D + "/json", exist_ok=True)
    for src in sorted(glob.glob(C + "/*/SOURCE.txt")):
        repo = os.path.basename(os.path.dirname(src))
        if only and repo not in only:
            continue
        dirs = open(src).readline().rstrip("\n").split("\t")[3].split()
        roots = [f"{C}/{repo}/{d}" if d != "." else f"{C}/{repo}" for d in dirs]
        cwd = f"{D}/json/{repo}.cwd"
        os.makedirs(cwd, exist_ok=True)
        rs = ", ".join(f'"{r}"' for r in roots)
        open(cwd + "/greenlight.toml", "w").write(f"[detekt]\nrule-sources = [{rs}]\n")
        r = sh([GL, "rules", "--sources", "--json"], cwd=cwd)
        rules = json.loads(r.stdout or "[]")
        sets = collections.OrderedDict()
        for x in rules:
            sets.setdefault(x["set"], []).append(x["id"])
        yml = f"{D}/json/{repo}.yml"
        with open(yml, "w") as f:
            for s, ids in sets.items():
                f.write(f"{s}:\n  active: true\n")
                for i in ids:
                    f.write(f"  {i}:\n    active: true\n")
        open(cwd + "/greenlight.toml", "w").write(f'[detekt]\nconfig = "{yml}"\nbuild-upon-default-config = false\nrule-sources = [{rs}]\n')
        r = sh([GL, "rules", "--sources", "--json"], cwd=cwd)
        open(f"{D}/json/{repo}.on.json", "w").write(r.stdout)


def modules():
    """The 1.x modules with at least one admitted ('runs') rule: name, repo, dir, rules."""
    out = []
    for f in sorted(glob.glob(D + "/json/*.on.json")):
        repo = os.path.basename(f)[:-8]
        data = json.load(open(f))
        src = open(f"{C}/{repo}/SOURCE.txt").readline().rstrip("\n").split("\t")
        dirs = src[3].split()
        groups = collections.OrderedDict()
        for x in data:
            if x["api"] != "1.x" or not x["runs"]:
                continue
            md = None
            for d in sorted(dirs, key=len, reverse=True):
                if x["file"].startswith(f"{C}/{repo}/{d}/") or (d == "." and x["file"].startswith(f"{C}/{repo}/")):
                    md = d
                    break
            if md is None:
                print("no module for", x["file"], file=sys.stderr)
                continue
            groups.setdefault(md, []).append((x["set"], x["id"]))
        for md, rules in groups.items():
            name = repo + ("" if len(dirs) == 1 else "@" + os.path.basename(md))
            out.append({"name": name, "repo": repo, "dir": md, "rules": rules})
    return out


if __name__ == "__main__":
    if "--refresh" in sys.argv:
        refresh_json(tuple(a for a in sys.argv[1:] if a != "--refresh"))
    ms = modules()
    for m in ms:
        print(m["name"], m["dir"], len(m["rules"]))
    print(len(ms), "modules", sum(len(m["rules"]) for m in ms), "rules")
