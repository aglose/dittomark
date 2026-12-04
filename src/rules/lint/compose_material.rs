//! Androidx compose material and material3 lint: the checks that ship inside the libraries' AARs
//! (`Material3IssueRegistry`, material3 1.5.0; `MaterialIssueRegistry`, material 1.12.1).
//!
//! Source: androidx `compose/material3/material3-lint` (`MaterialImportDetector`,
//! `ScaffoldPaddingDetector`) and `compose/material/material-lint` (`ScaffoldPaddingDetector`,
//! `ColorsDetector`), with `compose/lint/common` (`KotlinUtils.kt`: `findUnreferencedParameters`).
//! Issues: UsingMaterialAndMaterial3Libraries, UnusedMaterial3ScaffoldPaddingParameter,
//! UnusedMaterialScaffoldPaddingParameter; not ported: ConflictingOnColor.
//!
//! lint runs these checks in a module only when the library that ships them is among the module's
//! dependencies. For the two Scaffold issues that is implied by what they look for (a call of that
//! library's `Scaffold`). For UsingMaterialAndMaterial3Libraries it is not: the check is about
//! `androidx.compose.material` imports and ships with material3. dittomark has no classpath, so it
//! goes by the sources: the check is on in a Gradle module where some Kotlin file imports from
//! `androidx.compose.material3`. A module that has material3 among its dependencies (perhaps only
//! through another module) and never imports it is the case this misses.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static MATERIAL_IMPORT: RuleMeta = RuleMeta {
    id: "UsingMaterialAndMaterial3Libraries",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static SCAFFOLD_M3: RuleMeta = RuleMeta {
    id: "UnusedMaterial3ScaffoldPaddingParameter",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static SCAFFOLD_M2: RuleMeta = RuleMeta {
    id: "UnusedMaterialScaffoldPaddingParameter",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MATERIAL_IMPORT, &SCAFFOLD_M3, &SCAFFOLD_M2];

/// Issues of this detector that dittomark does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[(
    "ConflictingOnColor",
    "compares each color argument by the text of the declaration it resolves to (a variable's last assignment, in any file) and maps positional arguments to the parameters of the resolved overload",
)];

const MATERIAL: &[u8] = b"androidx.compose.material";
const MATERIAL_DOT: &[u8] = b"androidx.compose.material.";
const MATERIAL3: &[u8] = b"androidx.compose.material3";
const M3_SCAFFOLD: &str = "androidx.compose.material3.Scaffold";
const M2_SCAFFOLD: &str = "androidx.compose.material.Scaffold";

/// Facts: a material import that the check would report (`M2_IMPORT`), and an import from
/// material3, which is how dittomark knows the module uses material3 (`M3_IMPORT`).
const M2_IMPORT: u16 = 1;
const M3_IMPORT: u16 = 2;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::ImportDirective, K::Call]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if f.tree.k(n) == K::ImportDirective {
            import(f, n, out);
            return;
        }
        // `Scaffold`, as imported, as a neighbour in its own package, or fully qualified. A call
        // under an import alias has another name: `kt_file` finds those.
        if callee_name(f, n) != Some(b"Scaffold") {
            return;
        }
        if names(f, n, b"Scaffold", M3_SCAFFOLD) {
            scaffold(f, n, &SCAFFOLD_M3, out);
        } else if names(f, n, b"Scaffold", M2_SCAFFOLD) {
            scaffold(f, n, &SCAFFOLD_M2, out);
        }
    }

    fn wants_kt_file(&self) -> bool {
        true
    }

    /// `import androidx.compose.material3.Scaffold as M3Scaffold`: lint goes by the function the
    /// call resolves to, so a call by the alias is checked too. Only a file with such an import
    /// (next to none) has its calls looked at here.
    fn kt_file(&self, f: &KtFile, out: &mut Sink) {
        for i in imports(f) {
            let Some(alias) = i.alias else { continue };
            if i.star || alias == b"Scaffold" {
                continue;
            }
            let issue = if i.path == M3_SCAFFOLD.as_bytes() {
                &SCAFFOLD_M3
            } else if i.path == M2_SCAFFOLD.as_bytes() {
                &SCAFFOLD_M2
            } else {
                continue;
            };
            for n in 0..f.tree.len() {
                if f.tree.k(n) == K::Call && callee_name(f, n) == Some(alias) && !is_selector(f, n) {
                    scaffold(f, n, issue, out);
                }
            }
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let m2 = p.own(M2_IMPORT);
        if m2.is_empty() {
            return;
        }
        // The modules that import from material3. Facts are ordered by file, not by module.
        let mut modules: Vec<u32> = p.own(M3_IMPORT).iter().map(|fact| p.module(fact.file)).collect();
        modules.sort_unstable();
        modules.dedup();
        for fact in m2 {
            if modules.binary_search(&p.module(fact.file)).is_ok() {
                out.report(&MATERIAL_IMPORT, fact, "Using a material import while also using the material3 library");
            }
        }
    }
}

/// `MaterialImportDetector.visitImportStatement`. The detector tests the text of the imported
/// name (without `.*` and without an alias) with `contains`, so, as in lint:
/// `foo.androidx.compose.material.X` is reported, and anything that merely contains an allowed
/// subpackage's name (`androidx.compose.material.iconsfoo.X`) is not.
fn import(f: &KtFile, n: u32, out: &mut Sink) {
    let Some((start, end)) = import_path(f, n) else { return };
    let path = &f.src[start as usize..end as usize];
    if path.len() < MATERIAL.len() {
        return;
    }
    if path == MATERIAL3 || (path.starts_with(MATERIAL3) && path[MATERIAL3.len()] == b'.') {
        out.fact(M3_IMPORT, n, start, b"", b"", b"", 0);
        return;
    }
    if path != MATERIAL && !contains(path, MATERIAL_DOT) {
        return;
    }
    if contains(path, b"androidx.compose.material.icons")
        || contains(path, b"androidx.compose.material.ripple")
        || contains(path, b"androidx.compose.material.pullrefresh")
        || path == b"androidx.compose.material.ExperimentalMaterialApi"
    {
        return;
    }
    out.fact(M2_IMPORT, n, start, b"", b"", b"", 0);
}

/// The imported name of an import directive, as byte offsets: from its first name to its last,
/// leaving out `.*` and `as Alias`.
fn import_path(f: &KtFile, n: u32) -> Option<(u32, u32)> {
    let r = f.tok_range(n);
    let mut i = r.start + 1;
    if i >= r.end {
        return None;
    }
    let start = f.tok(i).start;
    let mut end = f.tok(i).end;
    i += 1;
    while i < r.end {
        let t = f.tok(i);
        match t.kind {
            T::Dot | T::Mul => {}
            T::As => break,
            _ => end = t.end,
        }
        i += 1;
    }
    Some((start, end))
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.len() >= needle.len() && hay.windows(needle.len()).any(|w| w == needle)
}

/// Whether the call is the selector of a qualified expression (`x.Scaffold { }`).
fn is_selector(f: &KtFile, call: u32) -> bool {
    match f.tree.parent_of(call) {
        Some(p) if matches!(f.tree.k(p), K::DotQualified | K::SafeQualified) => f.tree.first_child(p) != Some(call),
        _ => false,
    }
}

/// Whether a call whose callee is `simple` names the top-level function `fq`: unqualified and
/// imported (or in the function's own package), or qualified with exactly its package.
fn names(f: &KtFile, call: u32, simple: &[u8], fq: &str) -> bool {
    if is_selector(f, call) {
        let p = f.tree.parent_of(call).unwrap_or(call);
        let pkg = &fq.as_bytes()[..fq.len() - simple.len() - 1];
        return f.tree.k(p) == K::DotQualified && f.tree.first_child(p).map_or(false, |r| f.text(r) == pkg);
    }
    refers_to(f, simple, fq)
}

/// `ScaffoldPaddingDetector.visitMethodCall`, once the call is known to be the library's
/// `Scaffold`: the lambda given for `content`, and each of its parameters that nothing in it
/// refers to.
fn scaffold(f: &KtFile, call: u32, issue: &'static RuleMeta, out: &mut Sink) {
    let Some(lambda) = content_lambda(f, call) else { return };
    let Some(fl) = f.tree.child(lambda, K::FunctionLiteral) else { return };
    if f.own_token(fl, T::Arrow).is_none() {
        // No parameters written: `content` takes one, so the lambda has an implicit `it`, and
        // lint reports at the lambda, there being no parameter to point at.
        if usage(f, fl, b"it") == Use::Unreferenced {
            out.report(issue, call, f.span(lambda).0, "Content padding parameter it is not used");
        }
        return;
    }
    let Some(list) = f.tree.child(fl, K::ValueParameterList) else { return };
    for p in f.tree.children(list) {
        // A destructured parameter has no name of its own, and is skipped.
        if f.tree.k(p) != K::ValueParameter || f.tree.child(p, K::DestructuringDeclaration).is_some() {
            continue;
        }
        let Some(name) = f.name(p) else { continue };
        if usage(f, fl, name) == Use::Unreferenced {
            // Quirk: `_` is a name like any other here, and nothing can refer to it.
            let name = String::from_utf8_lossy(name);
            out.report(issue, call, f.span(p).0, format!("Content padding parameter {name} is not used"));
        }
    }
}

/// The argument for the parameter `content` when it is a lambda expression: the trailing lambda
/// (`content` is the last parameter of every `Scaffold` overload) or `content = { … }`. Anything
/// else there (a reference, an anonymous function, a labeled or parenthesized lambda) is not a
/// `ULambdaExpression` argument, and lint looks no further. A lambda passed by position inside
/// the parentheses is not recognised: which parameter it lands on depends on the overload.
fn content_lambda(f: &KtFile, call: u32) -> Option<u32> {
    for c in f.tree.children(call) {
        match f.tree.k(c) {
            K::LambdaArgument => return f.tree.first_child(c).filter(|&l| f.tree.k(l) == K::Lambda),
            K::ValueArgumentList => {
                for a in f.tree.children(c) {
                    if f.tree.k(a) != K::ValueArgument {
                        continue;
                    }
                    let Some(name) = f.tree.child(a, K::ValueArgumentName) else { continue };
                    if f.text(name) == b"content" {
                        return arg_expression(f, a).filter(|&l| f.tree.k(l) == K::Lambda);
                    }
                }
            }
            _ => {}
        }
    }
    None
}

#[derive(PartialEq, Eq)]
enum Use {
    Referenced,
    Unreferenced,
    /// Every reference is inside an inner lambda that may or may not have an implicit `it` of
    /// its own, which only the type expected of that lambda says.
    Unknown,
}

/// `LambdaParameterVisitor.isParameterReferenced`: whether some reference to `name` inside the
/// function literal is not shadowed by an inner lambda with a parameter of that name.
///
/// A reference is what PSI calls a `KtSimpleNameExpression`, which is more than it sounds: the
/// name of a named argument (`f(padding = 1)`), a label (`return@padding`) and an infix operator
/// count, as lint counts them; the name of a declaration does not.
///
/// An inner lambda that writes its parameters shadows by their names. One that writes none
/// shadows `it` if it has an implicit `it`, that is if the function type expected of it has one
/// parameter: lint asks the compiler, dittomark cannot, so a reference to `it` under such a lambda
/// decides nothing (`Use::Unknown` if there is no other).
fn usage(f: &KtFile, fl: u32, name: &[u8]) -> Use {
    let mut unknown = false;
    for n in f.tree.descendants(fl) {
        if reference_name(f, n) != Some(name) {
            continue;
        }
        let mut shadowed = false;
        let mut maybe = false;
        let mut p = f.tree.parent_of(n);
        while let Some(a) = p {
            if a == fl {
                break;
            }
            if f.tree.k(a) == K::FunctionLiteral {
                if f.own_token(a, T::Arrow).is_some() {
                    if declares(f, a, name) {
                        shadowed = true;
                        break;
                    }
                } else if name == b"it" {
                    maybe = true;
                }
            }
            p = f.tree.parent_of(a);
        }
        if shadowed {
            continue;
        }
        if !maybe {
            return Use::Referenced;
        }
        unknown = true;
    }
    if unknown {
        Use::Unknown
    } else {
        Use::Unreferenced
    }
}

/// The name a node refers to, if it is one of PSI's simple name expressions.
fn reference_name<'a>(f: &KtFile<'a>, n: u32) -> Option<&'a [u8]> {
    let t = match f.tree.k(n) {
        K::NameRef | K::OperationRef | K::ValueArgumentName => f.text(n),
        // `$name` in a string.
        K::ShortTemplateEntry => f.text(n).get(1..)?,
        // `@label` after `return`, `label@` before an expression.
        K::LabelQualifier => {
            let t = f.text(n);
            match (t.first(), t.last()) {
                (Some(b'@'), _) => &t[1..],
                (_, Some(b'@')) => &t[..t.len() - 1],
                _ => t,
            }
        }
        _ => return None,
    };
    Some(if t.len() >= 2 && t[0] == b'`' { &t[1..t.len() - 1] } else { t })
}

/// Whether a lambda with written parameters has one, not destructured, of this name.
fn declares(f: &KtFile, fl: u32, name: &[u8]) -> bool {
    let Some(list) = f.tree.child(fl, K::ValueParameterList) else { return false };
    f.tree.children(list).any(|p| f.tree.k(p) == K::ValueParameter && f.tree.child(p, K::DestructuringDeclaration).is_none() && f.name(p) == Some(name))
}
