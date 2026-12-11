#!/usr/bin/env python3
"""Generate src/rulesrc/psi/gen.rs from the reflection tables of the pinned detekt jars.

    python3 -I tools/rulesrc/gen-rust.py            # rewrite src/rulesrc/psi/gen.rs
    python3 -I tools/rulesrc/gen-rust.py --check    # exit 1 if the committed file is stale

Inputs (committed, written by tools/rulesrc/gen-tables.sh):
  tools/rulesrc/generated/1.23.8/{kt-hierarchy,visitor-chain}.json         -> detekt 1.x (V1)
  tools/rulesrc/generated/2.0.0-alpha.7/{kt-hierarchy,visitor-chain}.json  -> detekt 2.x (V2)
(2.0.0-alpha.5's tables are identical to alpha.7's; the script checks that.)

Output: one class table for both generations (a class has per-generation ancestors and accept
method, or is absent from a generation), and one visitor table per generation. A few IntelliJ
classes and `PsiElementVisitor` methods are not in the reflection output (the dump starts at
`KtElement` and `KtVisitor`); they are added from HAND_CLASSES / HAND_VISITORS below and marked
`hand: true`, to be proven by the member dump like everything else.
"""
import json
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
GEN = os.path.join(ROOT, "tools", "rulesrc", "generated")
OUT = os.path.join(ROOT, "src", "rulesrc", "psi", "gen.rs")
V1, V2, V2_ALT = "1.23.8", "2.0.0-alpha.7", "2.0.0-alpha.5"

# name -> (fq, kind, ancestors): IntelliJ classes rules name and the view hands out (leaves,
# comments, KDoc), and the interfaces the reflection output only names as ancestors.
HAND_CLASSES = {
    "PsiElement": ("com.intellij.psi.PsiElement", "interface", []),
    "NavigatablePsiElement": ("com.intellij.psi.NavigatablePsiElement", "interface", ["PsiElement"]),
    "PsiNamedElement": ("com.intellij.psi.PsiNamedElement", "interface", ["PsiElement"]),
    "PsiNameIdentifierOwner": ("com.intellij.psi.PsiNameIdentifierOwner", "interface", ["PsiNamedElement", "PsiElement"]),
    "PsiFile": ("com.intellij.psi.PsiFile", "interface", ["PsiElement"]),
    "LeafPsiElement": ("com.intellij.psi.impl.source.tree.LeafPsiElement", "class", ["PsiElement"]),
    "PsiWhiteSpace": ("com.intellij.psi.PsiWhiteSpace", "interface", ["PsiElement"]),
    "PsiWhiteSpaceImpl": ("com.intellij.psi.impl.source.tree.PsiWhiteSpaceImpl", "class", ["LeafPsiElement", "PsiWhiteSpace", "PsiElement"]),
    "PsiComment": ("com.intellij.psi.PsiComment", "interface", ["PsiElement"]),
    "PsiCommentImpl": ("com.intellij.psi.impl.source.tree.PsiCommentImpl", "class", ["LeafPsiElement", "PsiComment", "PsiElement"]),
    "PsiErrorElement": ("com.intellij.psi.PsiErrorElement", "interface", ["PsiElement"]),
    "PsiErrorElementImpl": ("com.intellij.psi.impl.source.tree.PsiErrorElementImpl", "class", ["PsiErrorElement", "PsiElement"]),
    "KDoc": ("org.jetbrains.kotlin.kdoc.psi.api.KDoc", "interface", ["PsiComment", "PsiElement"]),
    "KDocImpl": ("org.jetbrains.kotlin.kdoc.psi.impl.KDocImpl", "class", ["KDoc", "PsiComment", "PsiElement"]),
    "KDocTag": ("org.jetbrains.kotlin.kdoc.psi.impl.KDocTag", "class", ["PsiElement"]),
    "KDocSection": ("org.jetbrains.kotlin.kdoc.psi.impl.KDocSection", "class", ["KDocTag", "PsiElement"]),
}
# Referenced only as ancestors: IntelliJ interfaces that are PSI elements.
PSI_INTERFACES = {"NavigatablePsiElement", "PsiFile", "PsiNameIdentifierOwner", "PsiNamedElement"}

# PsiElementVisitor's own methods (KtVisitor's chains end in them): name, parameter class,
# default body (`delegate` to a method, or `children` for KtTreeVisitorVoid.visitElement).
HAND_VISITORS = [
    ("visitElement", "PsiElement", "children"),
    ("visitFile", "PsiFile", "visitElement"),
    ("visitComment", "PsiComment", "visitElement"),
    ("visitWhiteSpace", "PsiWhiteSpace", "visitElement"),
    ("visitErrorElement", "PsiErrorElement", "visitElement"),
]


def load(version, name):
    with open(os.path.join(GEN, version, name + ".json"), encoding="utf-8") as f:
        return json.load(f)


def main():
    h1, h2 = load(V1, "kt-hierarchy")["classes"], load(V2, "kt-hierarchy")["classes"]
    c1, c2 = load(V1, "visitor-chain")["ktVisitorMethods"], load(V2, "visitor-chain")["ktVisitorMethods"]
    if load(V2_ALT, "kt-hierarchy")["classes"] != h2 or load(V2_ALT, "visitor-chain")["ktVisitorMethods"] != c2:
        sys.exit(f"{V2_ALT} and {V2} tables differ: the 2.x view needs a version switch")

    # Classes: PsiElement first, then every other name sorted.
    info = {}  # name -> {fq, kind, hand, gens: {1: (ancestors, accept), 2: ...}}
    for gen, table in ((1, h1), (2, h2)):
        for c in table:
            e = info.setdefault(c["simpleName"], {"fq": c["fqn"], "kind": c["kind"], "hand": False, "gens": {}})
            e["gens"][gen] = (sorted(set(c["ancestors"]) - {c["simpleName"]}), c["acceptDispatch"])
    referenced = {a for e in info.values() for g in e["gens"].values() for a in g[0]}
    for name, (fq, kind, anc) in HAND_CLASSES.items():
        if name not in info:
            info[name] = {"fq": fq, "kind": kind, "hand": True, "gens": {1: (anc, None), 2: (anc, None)}}
    for name in sorted(referenced - set(info)):
        anc = ["PsiElement"] if name in PSI_INTERFACES else []
        info[name] = {"fq": "", "kind": "interface", "hand": True, "gens": {1: (anc, None), 2: (anc, None)}}
    names = ["PsiElement"] + sorted(n for n in info if n != "PsiElement")
    index = {n: i for i, n in enumerate(names)}

    def visitors(chain):
        rows = [(m["method"], m["paramSimple"], m["delegatesTo"][0] if m["delegatesTo"] else None) for m in chain]
        have = {r[0] for r in rows}
        rows += [(n, p, d) for (n, p, d) in HAND_VISITORS if n not in have]
        rows.sort(key=lambda r: (r[0] != "visitElement", r[0]))
        at = {r[0]: i for i, r in enumerate(rows)}
        out = []
        for name, param, d in rows:
            if d == "children":
                default = "Default::AcceptChildren"
            elif d is None:
                default = "Default::Nothing"
            else:
                default = f"Default::Delegate({at[d]})"
            hand = name in {v[0] for v in HAND_VISITORS}
            out.append(f'    VisitorInfo {{ name: "{name}", param: "{param}", param_class: {index.get(param, 0)}, default: {default}, hand: {str(hand).lower()} }},')
        return out, at

    v1_rows, v1_at = visitors(c1)
    v2_rows, v2_at = visitors(c2)

    def gen_info(e, gen, at):
        g = e["gens"].get(gen)
        if g is None:
            return "None"
        anc = ", ".join(str(index[a]) for a in g[0])
        accept = f"Some({at[g[1]]})" if g[1] is not None and g[1] in at else "None"
        return f"Some(GenInfo {{ ancestors: &[{anc}], accept: {accept} }})"

    lines = [
        "//! GENERATED by `tools/rulesrc/gen-rust.py` from `tools/rulesrc/generated/{1.23.8,2.0.0-alpha.7}`:",
        "//! do not edit by hand. Regenerate with `python3 -I tools/rulesrc/gen-rust.py` (`--check` says",
        "//! whether this file is current).",
        "//!",
        "//! `CLASSES`: every PSI class or interface a rule may name, `PsiElement` first, with its",
        "//! ancestors (transitive, by index) and the visitor method its `accept` calls, per generation",
        "//! (`v1`: detekt 1.23.8's compiler; `v2`: 2.0.0-alpha.5 / alpha.7's). `VISITORS_V1` /",
        "//! `VISITORS_V2`: every `KtVisitorVoid` method with what its default body calls. `hand`: added",
        "//! by the script (not in the reflection output), to be proven like the rest.",
        "",
        "use super::classes::{GenInfo, PsiClassInfo, PsiKind};",
        "use super::visit::{Default, VisitorInfo};",
        "",
        "pub static CLASSES: &[PsiClassInfo] = &[",
    ]
    kinds = {"class": "PsiKind::Class", "abstract": "PsiKind::Abstract", "interface": "PsiKind::Interface"}
    for n in names:
        e = info[n]
        lines.append(f'    PsiClassInfo {{ name: "{n}", fq: "{e["fq"]}", kind: {kinds[e["kind"]]}, v1: {gen_info(e, 1, v1_at)}, v2: {gen_info(e, 2, v2_at)}, hand: {str(e["hand"]).lower()} }},')
    lines.append("];")
    lines.append("")
    lines.append("pub static VISITORS_V1: &[VisitorInfo] = &[")
    lines += v1_rows
    lines.append("];")
    lines.append("")
    lines.append("pub static VISITORS_V2: &[VisitorInfo] = &[")
    lines += v2_rows
    lines.append("];")
    text = "\n".join(lines) + "\n"
    if "--check" in sys.argv:
        with open(OUT, encoding="utf-8") as f:
            if f.read() != text:
                sys.exit(f"{OUT} is stale: run python3 -I tools/rulesrc/gen-rust.py")
        return
    with open(OUT, "w", encoding="utf-8") as f:
        f.write(text)
    print(f"wrote {OUT}: {len(names)} classes, {len(v1_rows)} + {len(v2_rows)} visitor methods")


if __name__ == "__main__":
    main()
