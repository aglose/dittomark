//! lint's `MissingInflatedIdDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/MissingInflatedIdDetector.kt`.
//! Issues:
//! - MissingInflatedId: ID not found in inflated resource (xml-cross)
//!
//! Kotlin only (greenlight does not parse Java). A `findViewById(…)` / `requireViewById(…)` call
//! whose first argument is a resource reference: lint takes the layout from the first statement
//! of the nearest enclosing block that is a `setContentView(…)` call (written as a plain call,
//! anywhere in the block, before or after), and reports the first argument when every layout of
//! that name in the project defines no such id (a layout with an `<include>` anywhere is taken to
//! define every id; an `android:id` matches after `@+id/` or `@id/` is stripped, so `@+id/a.b`
//! does not define `a_b`). A layout lint does not find is not reported (the command line's
//! global analysis); in a Gradle build the layouts are those of the call's own module (lint's
//! `PROJECT_ONLY`).
//!
//! What lint 9.6 does, measured:
//! - A call with a receiver (`view.findViewById(…)`) is never reported: the detector needs the
//!   receiver to resolve to a `ULocalVariable`, which K2 UAST does not give.
//! - A `when` branch's braces are not a block (UAST has an expression list there); `if`, `try`,
//!   `catch`, `finally`, loop, function, accessor and `init` bodies are, and so is the body of a
//!   function or getter written `= expression` (UAST wraps it in a block of its own, with an
//!   implicit `return`): a call there is never reported. A property initializer is no block: a
//!   local class's or object's property finds the block around the class.
//! - Resource arguments are read as `ResourceEvaluator` does: `R.type.name` (any package; not
//!   `android.R`), through parentheses, `if (true)`/`if (false)`, and a local variable's value.
//!
//! Known gaps (lint may report where greenlight does not): calls inside a lambda, an anonymous
//! function or an extension function (lint 9.6 reports there only when the lambda's or receiver's
//! type does not involve an `Activity`, as measured: `also`/`run`/`with` on `this` and
//! `fun Activity.f()` report nothing, `"x".also { … }` does; that needs types); a resource
//! reached through a property, a function, an import of an `R` field, a reassigned `var` (lint's
//! last-assignment search) or a constant condition other than a literal; a layout found only in
//! another module of a Gradle build (lint's deferred check against the app and its
//! dependencies).

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static MISSING_INFLATED_ID: RuleMeta = RuleMeta {
    id: "MissingInflatedId",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&MISSING_INFLATED_ID];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A call to check: `a` the layout's name, `b` the id's name.
const CALL: u16 = 1;
/// A layout file, or a values file defining a layout: `a` its `android:id` values with `@+id/` or
/// `@id/` stripped, each followed by a NUL; `n` is 1 if it has an `<include>`.
const IDS: u16 = 2;

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let Some(name) = callee_name(f, n) else { return };
        if name != b"findViewById" && name != b"requireViewById" {
            return;
        }
        let tree = f.tree;
        let Some(parent) = tree.parent_of(n) else { return };
        if matches!(tree.k(parent), K::DotQualified | K::SafeQualified) && tree.first_child(parent) != Some(n) {
            // A receiver: never reported by lint 9.6 (see above).
            return;
        }
        // Not inside a lambda, an anonymous function or an extension (see the known gaps).
        let mut a = parent;
        loop {
            match tree.k(a) {
                K::Lambda | K::FunctionLiteral => return,
                K::Fun | K::Property if f.name(a).is_none() || receiver_type(f, a).is_some() => return,
                _ => {}
            }
            match tree.parent_of(a) {
                Some(p) => a = p,
                None => break,
            }
        }
        // `getParentOfType<UBlockExpression>`: a `when` branch's braces are not one; a function
        // or getter with an expression body has one of its own in UAST, holding only an implicit
        // `return`. A parameter's default value is outside it. (Constructors: not measured.)
        let mut block = n;
        loop {
            let cur = block;
            let Some(p) = tree.parent_of(block) else { return };
            block = p;
            match tree.k(p) {
                K::Block if tree.parent_of(p).is_none_or(|q| tree.k(q) != K::WhenEntry) => break,
                K::Fun | K::PropertyAccessor if tree.k(cur) != K::ValueParameterList => return,
                K::SecondaryConstructor | K::PrimaryConstructor => return,
                _ => {}
            }
        }
        let mut layout = None;
        for stmt in tree.children(block) {
            let stmt = skip_parens(f, stmt);
            if tree.k(stmt) == K::Call && callee_name(f, stmt) == Some(b"setContentView") {
                layout = first_arg(f, stmt).and_then(|e| resource(f, e, 0));
                break;
            }
        }
        let Some(layout) = layout else { return };
        let Some(arg) = first_arg(f, n) else { return };
        let Some(id) = resource(f, arg, 0) else { return };
        out.fact(CALL, n, f.span(arg).0, layout, id, b"", 0);
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Layout, XmlKind::Values]
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        let Some(root) = f.root() else { return };
        if f.kind == XmlKind::Values && !f.children(root).any(|c| value_type(f, c) == Some(b"layout")) {
            // Only a file that defines a layout is ever read.
            return;
        }
        // What lint's pull parser meets: an `include` tag (by local name), `android:id` values.
        let mut ids = Vec::new();
        let mut include = 0;
        for e in f.elems() {
            let tag = f.name(e);
            let local = tag.iter().rposition(|&b| b == b':').map_or(tag, |i| &tag[i + 1..]);
            if local == b"include" {
                include = 1;
            }
            if let Some(a) = f.attr_uri(e, ANDROID_URI, b"id") {
                let v = f.value(a);
                let id = v.strip_prefix(b"@+id/").or_else(|| v.strip_prefix(b"@id/")).unwrap_or(&v);
                ids.extend_from_slice(id);
                ids.push(0);
            }
        }
        out.fact(IDS, root, f.elem(root).start, &ids, b"", b"", include);
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let calls = p.own(CALL);
        if calls.is_empty() {
            return;
        }
        let layouts: Vec<&Fact> = p.core(core::RES_DEF).iter().filter(|d| p.s(d.a) == b"layout" && !p.in_test_sources(d.file)).collect();
        let files = p.own(IDS);
        let defines = |file: u32, id: &[u8]| -> bool {
            let Ok(i) = files.binary_search_by_key(&file, |x| x.file) else { return false };
            let fact = &files[i];
            fact.n != 0 || p.s(fact.a).split(|&b| b == 0).any(|x| x == id)
        };
        for call in calls {
            let (layout, id) = (p.s(call.a), p.s(call.b));
            let module = p.module(call.file);
            let mut found = false;
            let mut missing = true;
            for d in layouts.iter().filter(|d| p.s(d.b) == layout && (module == u32::MAX || p.module(d.file) == module)) {
                found = true;
                if defines(d.file, id) {
                    missing = false;
                    break;
                }
            }
            if found && missing {
                out.report(
                    &MISSING_INFLATED_ID,
                    call,
                    format!("`@layout/{}` does not contain a declaration with id `{}`", String::from_utf8_lossy(layout), String::from_utf8_lossy(id)),
                );
            }
        }
    }
}

fn skip_parens(f: &KtFile, mut n: u32) -> u32 {
    while f.tree.k(n) == K::Parenthesized {
        match f.tree.last_child(n) {
            Some(c) => n = c,
            None => break,
        }
    }
    n
}

/// The expression of a call's first value argument (`valueArguments.first()`).
fn first_arg(f: &KtFile, call: u32) -> Option<u32> {
    value_args(f, call).next().and_then(|a| arg_expression(f, a))
}

/// The resource name an expression evaluates to (`ResourceEvaluator.getResource`), if greenlight can
/// tell and it is not a framework resource.
fn resource<'a>(f: &KtFile<'a>, e: u32, depth: u32) -> Option<&'a [u8]> {
    if depth > 16 {
        return None;
    }
    let tree = f.tree;
    let e = skip_parens(f, e);
    match tree.k(e) {
        K::DotQualified => {
            // `R.type.name`, a path of simple names: lint's `toAndroidReference`.
            let mut parts: Vec<u32> = Vec::new();
            let mut cur = e;
            loop {
                match tree.k(cur) {
                    K::DotQualified => {
                        let (recv, sel) = qualified_parts(f, cur)?;
                        if tree.k(sel) != K::NameRef {
                            return None;
                        }
                        parts.push(sel);
                        cur = recv;
                    }
                    K::NameRef => {
                        parts.push(cur);
                        break;
                    }
                    _ => return None,
                }
            }
            parts.reverse();
            let k = parts.len();
            if k < 3 || f.text(parts[k - 3]) != b"R" || !is_class_type(f.text(parts[k - 2])) {
                return None;
            }
            // The package: the path's (`android.R.id.x`), or, for a bare `R`, `android` if it
            // resolves to `android.R`.
            let framework = if k == 3 {
                refers_to(f, b"R", "android.R")
            } else {
                k == 4 && f.text(parts[0]) == b"android"
            };
            if framework {
                return None;
            }
            Some(f.text(parts[k - 1]))
        }
        K::If => {
            let cond = tree.child(e, K::Condition).and_then(|c| tree.first_child(c))?;
            if tree.k(cond) != K::BoolConst {
                return None;
            }
            let branch = if f.text(cond) == b"true" { tree.child(e, K::Then) } else { tree.child(e, K::Else) };
            resource(f, tree.first_child(branch?)?, depth + 1)
        }
        K::NameRef => {
            let prop = local_variable(f, e, f.text(e))?;
            let init = initializer(f, prop)?;
            if f.own_token(prop, T::Var).is_some() && is_reassigned(f, prop) {
                // lint's last-assignment search: not followed here.
                return None;
            }
            resource(f, init, depth + 1)
        }
        _ => None,
    }
}

/// `ResourceType.fromClassName`: the nested classes of `R`.
fn is_class_type(t: &[u8]) -> bool {
    matches!(
        t,
        b"anim" | b"animator" | b"array" | b"attr" | b"bool" | b"color" | b"dimen" | b"drawable" | b"font" | b"fraction" | b"id" | b"integer"
            | b"interpolator" | b"layout" | b"menu" | b"mipmap" | b"navigation" | b"plurals" | b"raw" | b"string" | b"style" | b"styleable"
            | b"transition" | b"xml"
    )
}

/// The local `val`/`var` (with an initializer, no delegate) a simple name refers to, if the
/// nearest declaration of that name in scope is one. Any other binding met first (a parameter, a
/// loop or `catch` variable, a destructured name, a member of an enclosing class) answers `None`.
fn local_variable(f: &KtFile, use_: u32, name: &[u8]) -> Option<u32> {
    let tree = f.tree;
    let named = |n: u32| f.name(n) == Some(name);
    let mut cur = use_;
    while let Some(p) = tree.parent_of(cur) {
        match tree.k(p) {
            K::Block => {
                let before: Vec<u32> = tree.children(p).take_while(|&c| c != cur).collect();
                for &c in before.iter().rev() {
                    match tree.k(c) {
                        K::Property if named(c) => {
                            return (tree.child(c, K::PropertyDelegate).is_none()).then_some(c);
                        }
                        K::DestructuringDeclaration if tree.children(c).any(|d| tree.k(d) == K::DestructuringEntry && named(d)) => return None,
                        _ => {}
                    }
                }
            }
            K::Fun | K::PropertyAccessor | K::Catch | K::For | K::FunctionLiteral => {
                let params = tree.child(p, K::ValueParameterList).into_iter().flat_map(|l| tree.children(l));
                if tree.children(p).filter(|&c| tree.k(c) == K::ValueParameter).chain(params).any(|v| binds(f, v, name)) {
                    return None;
                }
                if tree.k(p) == K::FunctionLiteral && name == b"it" {
                    return None;
                }
            }
            K::When => {
                if tree.children(p).any(|c| c != cur && tree.k(c) == K::Property && named(c)) {
                    return None;
                }
            }
            K::ClassBody | K::Class | K::ObjectDeclaration | K::File | K::Lambda => return None,
            _ => {}
        }
        cur = p;
    }
    None
}

/// A parameter binds the name, itself or through a destructuring.
fn binds(f: &KtFile, param: u32, name: &[u8]) -> bool {
    f.name(param) == Some(name)
        || f.tree.descendants(param).any(|d| f.tree.k(d) == K::DestructuringEntry && f.name(d) == Some(name))
}

/// Whether a local `var` is assigned anywhere after its declaration in its block.
fn is_reassigned(f: &KtFile, prop: u32) -> bool {
    let tree = f.tree;
    let Some(name) = f.name(prop) else { return true };
    let Some(block) = tree.parent_of(prop) else { return true };
    tree.descendants(block).any(|d| match tree.k(d) {
        K::Binary => {
            matches!(f.op_kind(d), T::Eq | T::PlusEq | T::MinusEq | T::MulEq | T::DivEq | T::PercEq)
                && tree.first_child(d).is_some_and(|l| tree.k(l) == K::NameRef && f.text(l) == name)
        }
        K::Prefix | K::Postfix => {
            matches!(f.op_kind(d), T::PlusPlus | T::MinusMinus)
                && tree.children(d).any(|l| tree.k(l) == K::NameRef && f.text(l) == name)
        }
        _ => false,
    })
}
