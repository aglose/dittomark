#!/usr/bin/env python3
"""Generate src/rulesrc/psi/gen.rs from the reflection tables of the pinned detekt jars.

    python3 -I tools/rulesrc/gen-rust.py            # rewrite src/rulesrc/psi/gen.rs
    python3 -I tools/rulesrc/gen-rust.py --check    # exit 1 if the committed file is stale

Inputs (committed, written by tools/rulesrc/gen-tables.sh):
  tools/rulesrc/generated/1.23.8/{kt-hierarchy,visitor-chain}.json         -> detekt 1.x (V1)
  tools/rulesrc/generated/2.0.0-alpha.7/{kt-hierarchy,visitor-chain}.json  -> detekt 2.x (V2)
  tools/rulesrc/generated/<both>/element-types.txt                          -> element types, token sets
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
# The visitor method a hand class's `accept` calls (IntelliJ's own `accept` overrides; proven by the
# walk goldens, `tests/fixtures/rulesrc/walk`).
HAND_ACCEPT = {
    "PsiWhiteSpaceImpl": "visitWhiteSpace",
    "PsiCommentImpl": "visitComment",
    "PsiErrorElementImpl": "visitErrorElement",
}

# PsiElementVisitor's own methods (KtVisitor's chains end in them): name, parameter class,
# default body (`delegate` to a method, or `children` for KtTreeVisitorVoid.visitElement).
HAND_VISITORS = [
    ("visitElement", "PsiElement", "children"),
    ("visitFile", "PsiFile", "visitElement"),
    ("visitComment", "PsiComment", "visitElement"),
    ("visitWhiteSpace", "PsiWhiteSpace", "visitElement"),
    ("visitErrorElement", "PsiErrorElement", "visitElement"),
]


HOLDERS = ["KtTokens", "KtNodeTypes", "KtStubElementTypes", "KDocTokens", "KDocElementTypes", "TokenType"]
# The Rust `Holder` of each holder class (`KDocElementTypes` has none: its types are KDoc
# internals, out of scope, listed under `Holder::None`).
RUST_HOLDER = {"KtTokens": "KtTokens", "KtNodeTypes": "KtNodeTypes", "KtStubElementTypes": "KtStubElementTypes",
               "KDocTokens": "KDocTokens", "KDocElementTypes": "None", "TokenType": "TokenType"}
# Constant classes that are leaves besides `KtToken`s.
LEAF_CLASSES = {"WhiteSpaceTokenType", "IElementType"}


def load_types(version):
    """(types, sets): types = [(holder, field, id, debug, class, flags)], sets = [(holder, field, [ids])]."""
    types, sets = [], []
    with open(os.path.join(GEN, version, "element-types.txt"), encoding="utf-8") as f:
        for line in f:
            p = line.rstrip("\n").split("\t")
            if p[0] == "T":
                types.append((p[1], p[2], int(p[3]), p[4], p[5], p[6]))
            elif p[0] == "S":
                sets.append((p[1], p[2], [x for x in p[3].split(",") if x]))
    return types, sets


def element_types():
    """Rust lines for ELEMENT_TYPES, ELEMENT_TYPE_GENS, ELEMENT_TYPE_ALIASES, TOKEN_SETS(_V1)."""
    per = {1: load_types(V1), 2: load_types(V2)}
    alt = load_types(V2_ALT)
    if alt != per[2]:
        sys.exit(f"{V2_ALT} and {V2} element types differ: the 2.x view needs a version switch")

    # One entry per distinct object, keyed by its first name (holder order, then field); an
    # object is the same in both generations when its first name is.
    def names_by_id(types):
        names = {}
        for (h, fld, i, debug, cls, flags) in types:
            names.setdefault(i, []).append((HOLDERS.index(h), fld, debug, cls, flags))
        return {i: sorted(v) for i, v in names.items()}

    entries = {}  # (holder idx, field) -> {debug, cls, flags, gens, names}
    local = {1: {}, 2: {}}  # gen -> the version's id -> key
    for gen in (1, 2):
        for i, names in names_by_id(per[gen][0]).items():
            key = names[0][:2]
            e = entries.setdefault(key, {"debug": names[0][2], "cls": names[0][3], "flags": names[0][4], "gens": set(), "names": set()})
            if e["debug"] != names[0][2]:
                sys.exit(f"{key}: the debug name differs between generations")
            e["gens"].add(gen)
            e["names"].update(n[:2] for n in names[1:])
            local[gen][i] = key
    keys = sorted(entries)
    index = {k: i + 1 for i, k in enumerate(keys)}
    out = ["pub static ELEMENT_TYPES: &[ElementTypeInfo] = &[", '    tok("UNKNOWN", Holder::None, "", false, false, false),']
    gens = ["pub static ELEMENT_TYPE_GENS: &[u8] = &[", "    3,"]
    aliases = ["pub static ELEMENT_TYPE_ALIASES: &[(Holder, &str, u16)] = &["]
    for k in keys:
        e = entries[k]
        composite = "t" not in e["flags"] and e["cls"] not in LEAF_CLASSES
        holder = RUST_HOLDER[HOLDERS[k[0]]]
        out.append(f'    tok("{e["debug"]}", Holder::{holder}, "{k[1]}", {str(composite).lower()}, {str("m" in e["flags"]).lower()}, {str("s" in e["flags"]).lower()}),')
        gens.append(f'    {sum(1 << (g - 1) for g in sorted(e["gens"]))},')
        for (h, fld) in sorted(e["names"]):
            aliases.append(f'    (Holder::{RUST_HOLDER[HOLDERS[h]]}, "{fld}", {index[k]}),')
    out.append("];")
    gens.append("];")
    aliases.append("];")
    sets_out = []
    for gen, name in ((2, "TOKEN_SETS"), (1, "TOKEN_SETS_V1")):
        sets_out.append(f"pub static {name}: &[(Holder, &str, &[u16])] = &[")
        for (h, fld, ids) in per[gen][1]:
            members = []
            for x in ids:
                if x.startswith("?"):
                    sys.exit(f"{h}.{fld}: a member no holder names ({x})")
                members.append(str(index[local[gen][int(x)]]))
            sets_out.append(f'    (Holder::{RUST_HOLDER[h]}, "{fld}", &[{", ".join(members)}]),')
        sets_out.append("];")
        sets_out.append("")
    return out + [""] + gens + [""] + aliases + [""] + sets_out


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
            acc = HAND_ACCEPT.get(name)
            info[name] = {"fq": fq, "kind": kind, "hand": True, "gens": {1: (anc, acc), 2: (anc, acc)}}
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
        return out, at, [r[0] for r in rows]

    v1_rows, v1_at, v1_names = visitors(c1)
    v2_rows, v2_at, v2_names = visitors(c2)

    def overridable(version, names):
        # A rule (a `KtVisitorVoid`) overrides only the one-argument methods `KtVisitorVoid`
        # declares, and PsiElementVisitor's own; a `KtVisitor` method it does not declare
        # (`visitTypeElement`) is passed through by the two-argument defaults.
        void = load(version, "visitor-chain")["visitorSubclasses"]["org.jetbrains.kotlin.psi.KtVisitorVoid"]["methods"]
        one = {m["name"] for m in void if m["desc"].endswith(")V") and m["desc"].count(";") == 1}
        hand = {v[0] for v in HAND_VISITORS}
        return ["    " + str(n in one or n in hand).lower() + "," for n in names]

    def reachable(version, names):
        # `accept` and the `KtVisitor` default bodies make two-argument calls; only a method
        # whose `(T, Void)` bridge `KtVisitorVoid` declares passes on to the one-argument
        # method a rule overrides (1.x `visitContextReceiverList` and `visitImportAlias` have
        # none: their overrides never run from a walk).
        void = load(version, "visitor-chain")["visitorSubclasses"]["org.jetbrains.kotlin.psi.KtVisitorVoid"]["methods"]
        two = {m["name"] for m in void if m["desc"].endswith("Ljava/lang/Void;")}
        hand = {v[0] for v in HAND_VISITORS}
        return ["    " + str(n in two or n in hand).lower() + "," for n in names]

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
        "//!",
        "//! `ELEMENT_TYPES`: every `IElementType` constant of `KtTokens`, `KtNodeTypes`,",
        "//! `KtStubElementTypes`, `KDocTokens`, `KDocElementTypes` and `TokenType` (index 0 `UNKNOWN`),",
        "//! one entry per object, under its first name; `ELEMENT_TYPE_GENS`: bit 0 detekt 1.x, bit 1",
        "//! 2.x; `ELEMENT_TYPE_ALIASES`: the other fields holding the same object",
        "//! (`KtNodeTypes.CLASS` is `KtStubElementTypes.CLASS`); `TOKEN_SETS` (2.x) / `TOKEN_SETS_V1`:",
        "//! every `TokenSet` constant, members in `getTypes()` order.",
        "",
        "use super::classes::{GenInfo, PsiClassInfo, PsiKind};",
        "use super::tokens::{tok, ElementTypeInfo, Holder};",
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
    lines.append("")
    lines.append("/// Per `VISITORS_V1` method: whether a rule can override it (`KtVisitorVoid` declares it).")
    lines.append("pub static OVERRIDABLE_V1: &[bool] = &[")
    lines += overridable(V1, v1_names)
    lines.append("];")
    lines.append("")
    lines.append("/// Per `VISITORS_V2` method: whether a rule can override it (`KtVisitorVoid` declares it).")
    lines.append("pub static OVERRIDABLE_V2: &[bool] = &[")
    lines += overridable(V2, v2_names)
    lines.append("];")
    lines.append("")
    for gen, version, names in (("V1", V1, v1_names), ("V2", V2, v2_names)):
        lines.append(f"/// Per `VISITORS_{gen}` method: whether a two-argument call of it (`accept`, a default")
        lines.append("/// body) reaches a rule's override: `KtVisitorVoid` declares its `(T, Void)` bridge.")
        lines.append(f"pub static REACHABLE_{gen}: &[bool] = &[")
        lines += reachable(version, names)
        lines.append("];")
        lines.append("")
    lines += element_types()
    while lines[-1] == "":
        lines.pop()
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
