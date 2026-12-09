//! Androidx compose material and material3 lint: the checks that ship inside the libraries' AARs
//! (`Material3IssueRegistry`, material3 1.5.0; `MaterialIssueRegistry`, material 1.12.1).
//!
//! Source: androidx `compose/material3/material3-lint` (`MaterialImportDetector`,
//! `ScaffoldPaddingDetector`) and `compose/material/material-lint` (`ScaffoldPaddingDetector`,
//! `ColorsDetector`), with `compose/lint/common` (`KotlinUtils.kt`: `findUnreferencedParameters`).
//! Issues: UsingMaterialAndMaterial3Libraries, UnusedMaterial3ScaffoldPaddingParameter,
//! UnusedMaterialScaffoldPaddingParameter, ConflictingOnColor.
//!
//! lint runs these checks in a module only when the library that ships them is among the module's
//! dependencies. For the two Scaffold issues and ConflictingOnColor that is implied by what they
//! look for (a call of that library's `Scaffold` / `lightColors` / `darkColors`). For
//! UsingMaterialAndMaterial3Libraries it is not: the check is about `androidx.compose.material`
//! imports and ships with material3. greenlight has no classpath, so it goes by the sources: the
//! check is on in a Gradle module where some Kotlin file imports from `androidx.compose.material3`.
//! A module that has material3 among its dependencies (perhaps only through another module) and
//! never imports it is the case this misses.

use super::types::Typed;
use crate::kotlin::KtWorkspace;
use crate::rules::prelude::*;
use crate::sem::infer::{Qual, Val};
use crate::sem::stub::{flag, DeclId, DeclKind};
use crate::sem::ty::Ty;
use crate::sem::{Cache as SemCache, Cls, Local, Sem, SigKind};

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

pub static CONFLICTING_ON_COLOR: RuleMeta = RuleMeta {
    id: "ConflictingOnColor",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MATERIAL_IMPORT, &SCAFFOLD_M3, &SCAFFOLD_M2, &CONFLICTING_ON_COLOR];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const MATERIAL: &[u8] = b"androidx.compose.material";
const MATERIAL_DOT: &[u8] = b"androidx.compose.material.";
const MATERIAL3: &[u8] = b"androidx.compose.material3";
const M3_SCAFFOLD: &str = "androidx.compose.material3.Scaffold";
const M2_SCAFFOLD: &str = "androidx.compose.material.Scaffold";

/// Facts: a material import that the check would report (`M2_IMPORT`), and an import from
/// material3, which is how greenlight knows the module uses material3 (`M3_IMPORT`).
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

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Typed, n: u32, out: &mut Sink) {
        if out.is_enabled(&CONFLICTING_ON_COLOR) {
            check_conflicting_on_color(cx, n, out);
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
/// parameter: lint asks the compiler, greenlight cannot, so a reference to `it` under such a lambda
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

// --- ConflictingOnColor (ColorsDetector) -------------------------------------------------------

fn on_color_for(bg: &str) -> Option<&'static str> {
    match bg {
        "primary" | "primaryVariant" => Some("onPrimary"),
        "secondary" | "secondaryVariant" => Some("onSecondary"),
        "background" => Some("onBackground"),
        "surface" => Some("onSurface"),
        "error" => Some("onError"),
        _ => None,
    }
}

struct ParamArg<'a> {
    name: &'a str,
    arg_expr: Option<u32>,
    source_text: Option<String>,
}

fn may_be_colors_call(f: &KtFile, name: &[u8]) -> bool {
    if matches!(name, b"lightColors" | b"darkColors" | b"Colors") {
        return true;
    }
    imports(f).any(|i| {
        i.alias == Some(name)
            && matches!(
                i.path,
                b"androidx.compose.material.lightColors"
                    | b"androidx.compose.material.darkColors"
                    | b"androidx.compose.material.Colors"
            )
    })
}

fn check_conflicting_on_color(cx: &mut Typed, call: u32, out: &mut Sink) {
    let f = cx.f;
    let Some(name) = callee_name(f, call) else { return };
    if !may_be_colors_call(f, name) {
        return;
    }
    let Ok(callees) = cx.callees(call) else { return };
    if callees.len() != 1 {
        return;
    }
    let callee = &callees[0];
    let matched = match callee.sig.kind {
        SigKind::Ctor => {
            // `androidx.compose.material.Colors`'s compiled JVM constructor carries a synthetic
            // `DefaultConstructorMarker` for `value class Color` parameters, and lint 8.9.0 does
            // not fire on calls to the compiled constructor.
            callee.sig.decl.is_some() && &*callee.sig.owner == "androidx.compose.material.Colors"
        }
        SigKind::Fun => {
            !callee.sig.member
                && &*callee.sig.owner == "androidx.compose.material"
                && matches!(&*callee.sig.name, "lightColors" | "darkColors")
        }
        SigKind::Prop => false,
    };
    if !matched {
        return;
    }
    let Some(arg_pairs) = cx.arguments(call, callee) else { return };
    let sig = callee.sig.clone();
    let mut params_with_args: Vec<ParamArg<'_>> = Vec::with_capacity(sig.params.len());
    for (i, param) in sig.params.iter().enumerate() {
        let arg_expr = arg_pairs.iter().find_map(|&(e, idx)| (idx == i).then_some(e));
        let source_text = match arg_expr {
            Some(e) => resolve_to_decl_text(cx.sem, e, 0),
            None => default_param_decl_text(cx.sem, sig.decl, i),
        };
        params_with_args.push(ParamArg { name: &param.name, arg_expr, source_text });
    }

    // Group background color parameters with non-null resolved source text, preserving order.
    let mut bg_groups: Vec<(&str, Vec<usize>)> = Vec::new();
    for (idx, p) in params_with_args.iter().enumerate() {
        if on_color_for(p.name).is_none() {
            continue;
        }
        let Some(ref text) = p.source_text else { continue };
        if let Some((_, list)) = bg_groups.iter_mut().find(|(k, _)| *k == text.as_str()) {
            list.push(idx);
        } else {
            bg_groups.push((text.as_str(), vec![idx]));
        }
    }

    for (_, bg_indices) in bg_groups {
        // Map each background parameter to its corresponding `on` parameter, deduplicating by name.
        let mut on_indices: Vec<usize> = Vec::new();
        let mut all_found = true;
        for bg_i in bg_indices {
            let Some(on_name) = on_color_for(params_with_args[bg_i].name) else {
                all_found = false;
                break;
            };
            let Some(on_i) = params_with_args.iter().position(|p| p.name == on_name) else {
                all_found = false;
                break;
            };
            if !on_indices.contains(&on_i) {
                on_indices.push(on_i);
            }
        }
        if !all_found {
            continue;
        }
        // Group distinct `on` parameters by their `source_text` (including `None` as a key,
        // matching `ColorsDetector.kt`'s `groupBy { it.sourceText }`).
        let mut on_groups: Vec<(Option<&str>, Vec<usize>)> = Vec::new();
        for on_i in on_indices {
            let key = params_with_args[on_i].source_text.as_deref();
            if let Some((_, list)) = on_groups.iter_mut().find(|(k, _)| *k == key) {
                list.push(on_i);
            } else {
                on_groups.push((key, vec![on_i]));
            }
        }
        if on_groups.len() > 1 {
            for (_, group) in on_groups {
                for on_i in group {
                    if let Some(arg_expr) = params_with_args[on_i].arg_expr {
                        out.report(
                            &CONFLICTING_ON_COLOR,
                            arg_expr,
                            cx.f.span(arg_expr).0,
                            "Conflicting 'on' color for a given background",
                        );
                    }
                }
            }
        }
    }
}

/// If `decl` is a project Kotlin declaration, resolve the default expression of its `param_idx`-th
/// parameter. For compiled library functions (`decl == None`), `UParameter.uastInitializer` is null.
fn default_param_decl_text(sem: &mut Sem, decl: Option<DeclId>, param_idx: usize) -> Option<String> {
    let id = decl?;
    let other_fs = &sem.w.files[id.0 as usize];
    let decl_node = other_fs.decls[id.1 as usize].node;
    if other_fs.file == sem.fs.file {
        let param = value_params(sem.f, decl_node).nth(param_idx)?;
        let init = initializer(sem.f, param)?;
        resolve_to_decl_text(sem, init, 1)
    } else {
        let mut ws = KtWorkspace::default();
        ws.parse(&other_fs.src);
        let other_f = KtFile::new("", &other_fs.src, &ws.lexed, &ws.tree);
        let param = value_params(&other_f, decl_node).nth(param_idx)?;
        let init = initializer(&other_f, param)?;
        let mut tmp_cache = SemCache::default();
        let mut other_sem = Sem::new(&other_f, sem.w, other_fs, &mut tmp_cache);
        resolve_to_decl_text(&mut other_sem, init, 1)
    }
}

/// Mirrors `ParameterWithArgument.resolveToDeclarationText`: follows local variables (via last
/// assignment) and project properties/fields (in any file) recursively to the source text of the
/// underlying expression.
fn resolve_to_decl_text(sem: &mut Sem, expr: u32, depth: u8) -> Option<String> {
    let f = sem.f;
    let tree = f.tree;
    let fallback = || Some(f.text_str(expr).to_string());
    if depth > 16 {
        return fallback();
    }
    match tree.k(expr) {
        K::NameRef => {
            let name = f.text(expr);
            match sem.resolve_value(expr, name) {
                Val::Local(Local::Var(prop)) => {
                    if let Some(rhs) = find_last_local_assignment(sem, prop, expr) {
                        resolve_to_decl_text(sem, rhs, depth + 1)
                    } else {
                        fallback()
                    }
                }
                Val::Member(m) if m.sig.kind == SigKind::Prop => {
                    if let Some(id) = m.sig.decl {
                        resolve_decl_prop_text(sem, id, expr, depth + 1).or_else(fallback)
                    } else {
                        fallback()
                    }
                }
                Val::Top(sigs) if sigs.len() == 1 && sigs[0].kind == SigKind::Prop => {
                    if let Some(id) = sigs[0].decl {
                        resolve_decl_prop_text(sem, id, expr, depth + 1).or_else(fallback)
                    } else {
                        fallback()
                    }
                }
                _ => fallback(),
            }
        }
        K::DotQualified => {
            let Some((recv, sel)) = qualified_parts(f, expr) else { return fallback() };
            if tree.k(sel) != K::NameRef {
                return fallback();
            }
            let prop_name = f.text_str(sel).trim_matches('`');
            if let Some(id) = resolve_qualified_proj_prop(sem, recv, prop_name) {
                resolve_decl_prop_text(sem, id, expr, depth + 1).or_else(fallback)
            } else {
                fallback()
            }
        }
        _ => fallback(),
    }
}

fn resolve_qualified_proj_prop(sem: &mut Sem, recv: u32, prop_name: &str) -> Option<DeclId> {
    match sem.qualifier(recv) {
        Qual::Value => {
            let t = sem.type_of(recv);
            if !matches!(t, Ty::Class { .. }) {
                return None;
            }
            let (mems, _) = sem.members(&t, prop_name);
            mems.into_iter().find(|m| m.sig.kind == SigKind::Prop && m.sig.recv.is_none()).and_then(|m| m.sig.decl)
        }
        Qual::Class(fq) => {
            let t = sem.self_type(&fq);
            let (mems, _) = sem.members(&t, prop_name);
            if let Some(id) = mems.into_iter().find(|m| m.sig.kind == SigKind::Prop && m.sig.recv.is_none()).and_then(|m| m.sig.decl) {
                return Some(id);
            }
            // Check companion object of `fq`.
            let Cls::Proj(cid) = sem.class(&fq)? else { return None };
            let comp_fq = {
                let fs = &sem.w.files[cid.0 as usize];
                let d = &fs.decls[cid.1 as usize];
                d.children
                    .iter()
                    .copied()
                    .find(|&k| fs.decls[k as usize].kind == DeclKind::Companion)
                    .map(|k| fs.decls[k as usize].fq.clone())
            }?;
            let ct = sem.self_type(&comp_fq);
            let (cmems, _) = sem.members(&ct, prop_name);
            cmems.into_iter().find(|m| m.sig.kind == SigKind::Prop && m.sig.recv.is_none()).and_then(|m| m.sig.decl)
        }
        Qual::Package(pkg) => {
            let tops = sem.w.top_level(&pkg, prop_name);
            let mut props = tops.iter().copied().filter(|&id| sem.w.decl(id).kind == DeclKind::Prop);
            match (props.next(), props.next()) {
                (Some(id), None) => Some(id),
                _ => None,
            }
        }
        Qual::Unknown(_) => None,
    }
}

fn resolve_decl_prop_text(sem: &mut Sem, id: DeclId, usage: u32, depth: u8) -> Option<String> {
    let d = sem.w.decl(id);
    if d.flags & (flag::CTOR_PROP | flag::GETTER | flag::DELEGATED | flag::ABSTRACT) != 0 {
        return None;
    }
    let other_fs = &sem.w.files[id.0 as usize];
    let prop_node = d.node;
    if other_fs.file == sem.fs.file {
        let rhs = if d.flags & flag::VAR != 0 {
            find_last_decl_assignment(sem, id, usage).or_else(|| initializer(sem.f, prop_node))
        } else {
            initializer(sem.f, prop_node)
        }?;
        resolve_to_decl_text(sem, rhs, depth)
    } else {
        let mut ws = KtWorkspace::default();
        ws.parse(&other_fs.src);
        let other_f = KtFile::new("", &other_fs.src, &ws.lexed, &ws.tree);
        let init = initializer(&other_f, prop_node)?;
        let mut tmp_cache = SemCache::default();
        let mut other_sem = Sem::new(&other_f, sem.w, other_fs, &mut tmp_cache);
        resolve_to_decl_text(&mut other_sem, init, depth)
    }
}

/// Finds the last assignment to local variable `prop` before `usage` (including inside `if`/
/// `when`/`for`/`while`/`try` bodies in source order, matching `UastLintUtils.findLastAssignment`),
/// falling back to `prop`'s initializer.
fn find_last_local_assignment(sem: &mut Sem, prop: u32, usage: u32) -> Option<u32> {
    let f = sem.f;
    let tree = f.tree;
    if f.own_token(prop, T::Var).is_none() {
        return initializer(f, prop);
    }
    let Some(scope) = tree.parent_of(prop) else { return initializer(f, prop) };
    let mut last: Option<u32> = None;
    let mut stopped = false;
    scan_assignments_before(sem, scope, usage, &mut stopped, &mut |sem, lhs, rhs| {
        if matches!(sem.resolve_value(lhs, sem.f.text(lhs)), Val::Local(Local::Var(p)) if p == prop) {
            last = Some(rhs);
        }
    });
    last.or_else(|| initializer(f, prop))
}

/// Finds the last assignment to a file-local `var` property `id` before `usage` in the enclosing
/// function/accessor/initializer, if any.
fn find_last_decl_assignment(sem: &mut Sem, id: DeclId, usage: u32) -> Option<u32> {
    let f = sem.f;
    let tree = f.tree;
    let Some(scope) = tree.ancestor(usage, &[K::Fun, K::PropertyAccessor, K::ClassInitializer, K::SecondaryConstructor]) else {
        return None;
    };
    let mut last: Option<u32> = None;
    let mut stopped = false;
    scan_assignments_before(sem, scope, usage, &mut stopped, &mut |sem, lhs, rhs| {
        let matches = match sem.resolve_value(lhs, sem.f.text(lhs)) {
            Val::Member(m) => m.sig.decl == Some(id),
            Val::Top(sigs) => sigs.len() == 1 && sigs[0].decl == Some(id),
            _ => false,
        };
        if matches {
            last = Some(rhs);
        }
    });
    last
}

/// Pre-order traversal within `root` up to `usage`, invoking `on_assign` for each `lhs = rhs`
/// assignment where `lhs` is a `K::NameRef`. Stops as soon as `usage` is reached, and does not
/// descend into nested classes/objects/functions unless they contain `usage`.
fn scan_assignments_before(
    sem: &mut Sem,
    node: u32,
    usage: u32,
    stopped: &mut bool,
    on_assign: &mut impl FnMut(&mut Sem, u32, u32),
) {
    if *stopped {
        return;
    }
    if node == usage {
        *stopped = true;
        return;
    }
    let f = sem.f;
    let tree = f.tree;
    let k = tree.k(node);
    if matches!(k, K::Class | K::ObjectDeclaration | K::Fun) && !contains_node(f, node, usage) {
        return;
    }
    if k == K::Binary && f.op_kind(node) == T::Eq {
        if let (Some(lhs), Some(rhs)) = (tree.first_child(node), tree.last_child(node)) {
            if lhs != rhs && tree.k(lhs) == K::NameRef && !contains_node(f, node, usage) {
                on_assign(sem, lhs, rhs);
                return;
            }
        }
    }
    let kids: Vec<u32> = tree.children(node).collect();
    for c in kids {
        scan_assignments_before(sem, c, usage, stopped, on_assign);
        if *stopped {
            return;
        }
    }
}

fn contains_node(f: &KtFile, ancestor: u32, target: u32) -> bool {
    let mut cur = Some(target);
    while let Some(n) = cur {
        if n == ancestor {
            return true;
        }
        cur = f.tree.parent_of(n);
    }
    false
}
