#!/usr/bin/env python3
"""dumpall.py VERSION RECORDS OUT: the real KDocLexer's tokens (detekt VERSION's compiler) for every
record of RECORDS (doc comments, U+0001-separated), in KDocDump's format; the input of the ignored
test `kdoc_v1_tokens_equal_the_compilers` (tests/rulesrc_psi.rs). Compiles KDocDump.java on first use
into $GL_DIFF_WORK/kdoc-out."""
import os, subprocess, sys

H = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.dirname(H))
from common import D, jdk, detekt_jar


def dump(version, data):
    java, jar = jdk()
    out = D + "/kdoc-out"
    jarfile = detekt_jar(version)
    if not os.path.exists(out + "/KDocDump.class"):
        os.makedirs(out, exist_ok=True)
        javac = os.path.join(os.path.dirname(java), "javac")
        r = subprocess.run([javac, "-d", out, H + "/KDocDump.java"], capture_output=True, text=True)
        if r.returncode:
            sys.exit(r.stderr)
    r = subprocess.run([java, "-cp", f"{out}:{jarfile}", "KDocDump"], input=data, capture_output=True)
    if r.returncode:
        sys.exit(r.stderr.decode())
    return r.stdout


if __name__ == "__main__":
    version, rec, out = sys.argv[1:4]
    open(out, "wb").write(dump(version, open(rec, "rb").read()))
