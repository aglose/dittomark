//! lint's `TileServiceActivityDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/TileServiceActivityDetector.kt`.
//! Issues:
//! - StartActivityAndCollapseDeprecated: TileService.startActivityAndCollapse(Intent) is deprecated (kotlin-semantic)
//!
//! lint resolves the call to `TileService#startActivityAndCollapse` (`isMemberInSubClassOf`) and
//! asks for the type of its first argument: `android.content.Intent` is reported, a
//! `PendingIntent` is not. lintel has no types, so it reports only where the file itself proves
//! both (Kotlin only; lintel does not read Java):
//!
//! - the call is `TileService`'s: it has no receiver (or `this` / `super`) and is written inside
//!   a class whose supertype is `android.service.quicksettings.TileService` (by the file's
//!   imports) or a class of the same file that is one; or its receiver is a name the file
//!   declares with such a type;
//! - the argument is an `Intent`: an `Intent(…)` constructor call, possibly followed by `Intent`'s
//!   own methods that return the intent (`addFlags`, `setComponent`, …) or by `apply`/`also`; or a
//!   name (or a call of a function) that the file declares with the type `Intent` or initialises
//!   with such an expression.
//!
//! Anything else (a tile service whose base class is in another file, an intent that comes from
//! a call the file does not declare) needs types and is not reported.
//!
//! lint reports the same incident twice, as a warning while the target SDK is below 34 and as an
//! error from 34 on (`targetSdkLessThan` / `targetSdkAtLeast`): exactly one survives. lintel
//! notes the finding and decides its severity in `finish`, from the module's target SDK.

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static START_ACTIVITY_AND_COLLAPSE_DEPRECATED: RuleMeta = RuleMeta {
    id: "StartActivityAndCollapseDeprecated",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&START_ACTIVITY_AND_COLLAPSE_DEPRECATED];

/// Issues of this detector that lintel does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// A deprecated call, at its argument.
const CALL: u16 = 1;
const MESSAGE: &str = "TileService#startActivityAndCollapse(Intent) is deprecated. Use TileService#startActivityAndCollapse(PendingIntent) instead.";
/// `UPSIDE_DOWN_CAKE`.
const API_34: u32 = 34;

const TILE_SERVICE: types::Ty =
    types::Ty { simple: b"TileService", fq: "android.service.quicksettings.TileService", fluent: &[], class_literal_calls: &[], returned_by: &[] };

/// `Intent`'s methods that return the intent itself (android.jar, API 35).
const INTENT: types::Ty = types::Ty {
    simple: b"Intent",
    fq: "android.content.Intent",
    fluent: &[
        b"addCategory",
        b"addFlags",
        b"cloneFilter",
        b"putCharSequenceArrayListExtra",
        b"putExtra",
        b"putExtras",
        b"putIntegerArrayListExtra",
        b"putParcelableArrayListExtra",
        b"putStringArrayListExtra",
        b"replaceExtras",
        b"setAction",
        b"setClass",
        b"setClassName",
        b"setComponent",
        b"setData",
        b"setDataAndNormalize",
        b"setDataAndType",
        b"setDataAndTypeAndNormalize",
        b"setFlags",
        b"setIdentifier",
        b"setPackage",
        b"setType",
        b"setTypeAndNormalize",
    ],
    class_literal_calls: &[],
    returned_by: &[],
};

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
        if callee_name(f, n) != Some(b"startActivityAndCollapse") {
            return;
        }
        let Some(arg) = value_args(f, n).next().and_then(|a| arg_expression(f, a)) else { return };
        if !is_tile_service_call(f, n) || !types::has_type(f, arg, &INTENT, 0) {
            return;
        }
        // `context.getLocation(argument)`.
        out.fact(CALL, n, f.span(arg).0, b"", b"", b"", 0);
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        for fact in p.own(CALL) {
            // lint's `project.targetSdk`: the module's, else the configured one, else minSdk; -1
            // (unknown) is below every level.
            let target = p.module_info(fact.file).and_then(|m| m.target_sdk.or(m.min_sdk)).or(p.target_sdk).or(if p.min_sdk_known { Some(p.min_sdk) } else { None });
            let severity = if target.is_some_and(|t| t >= API_34) { None } else { Some(Severity::Warning) };
            out.report_with(&START_ACTIVITY_AND_COLLAPSE_DEPRECATED, fact, severity, MESSAGE);
        }
    }
}

/// Whether a `startActivityAndCollapse(…)` call is a call of the method of a `TileService`.
fn is_tile_service_call(f: &KtFile, call: u32) -> bool {
    let tree = f.tree;
    if let Some(p) = tree.parent_of(call) {
        if matches!(tree.k(p), K::DotQualified | K::SafeQualified) && tree.last_child(p) == Some(call) {
            let recv = deparenthesize(f, tree.first_child(p).unwrap());
            return match tree.k(recv) {
                K::This | K::Super => in_tile_service(f, call),
                _ => types::has_type(f, recv, &TILE_SERVICE, 0) || types::has_subclass_type(f, recv, &TILE_SERVICE),
            };
        }
    }
    in_tile_service(f, call)
}

/// Whether a node is written inside a class that is a `TileService`.
fn in_tile_service(f: &KtFile, n: u32) -> bool {
    let mut cur = f.tree.parent_of(n);
    while let Some(a) = cur {
        if matches!(f.tree.k(a), K::Class | K::ObjectDeclaration) && types::extends(f, a, &TILE_SERVICE, 0) {
            return true;
        }
        cur = f.tree.parent_of(a);
    }
    false
}

/// What one file says about the type of an expression: declared types, constructor calls, and the
/// names that lead to them. Used by the checks whose original asks lint for an expression's type
/// and that are still worth having where the file alone answers.
pub(super) mod types {
    use crate::rules::prelude::*;

    /// A class, and the ways an expression can visibly be of it.
    pub struct Ty {
        pub simple: &'static [u8],
        pub fq: &'static str,
        /// Methods of the class that return the receiver (or another instance of the class).
        pub fluent: &'static [&'static [u8]],
        /// Functions that return an instance of the class they are given as a class literal or a
        /// type argument: `getSystemService(X::class.java)`, `getSystemService<X>()`.
        pub class_literal_calls: &'static [&'static [u8]],
        /// Functions (by name and number of arguments) that return an instance of the class
        /// whatever their receiver (`getSharedPreferences(name, mode)`), unless the file declares
        /// a function of that name.
        pub returned_by: &'static [(&'static [u8], usize)],
    }

    /// The name a type reference names, without nullability or type arguments: `Intent` of
    /// `Intent?`, `a.b.C` of `a.b.C<T>`. `None` for function types and the like.
    pub fn type_name<'a>(f: &KtFile<'a>, type_ref: u32) -> Option<&'a [u8]> {
        let mut t = type_ref;
        loop {
            match f.tree.k(t) {
                K::TypeReference | K::NullableType => t = f.tree.first_child(t)?,
                K::UserType => break,
                _ => return None,
            }
        }
        let r = f.tok_range(t);
        let first = f.tok(r.start);
        let mut end = first.end;
        for i in r {
            let tk = f.tok(i);
            match tk.kind {
                T::Ident | T::Dot => end = tk.end,
                _ => break,
            }
        }
        Some(&f.src[first.start as usize..end as usize])
    }

    /// Whether a name written in this file (simple, aliased or fully qualified) is the class.
    pub fn names(f: &KtFile, written: &[u8], ty: &Ty) -> bool {
        if written.contains(&b'.') {
            return written == ty.fq.as_bytes();
        }
        refers_to(f, written, ty.fq)
    }

    pub fn type_ref_is(f: &KtFile, type_ref: u32, ty: &Ty) -> bool {
        type_name(f, type_ref).is_some_and(|n| names(f, n, ty))
    }

    /// Where the file declares the simple name used at `at`: the nearest local variable declared
    /// before it, parameter, property of an enclosing class, or top-level property. `None` when
    /// the file does not declare it (an inherited member, another file's declaration, `it`).
    /// The node is a `Property`, a `ValueParameter` or a `DestructuringEntry`.
    pub fn resolve_name(f: &KtFile, at: u32, name: &[u8]) -> Option<u32> {
        let tree = f.tree;
        let named = |d: u32| f.name(d) == Some(name);
        let mut child = at;
        let mut cur = tree.parent_of(at);
        // A primary constructor's plain parameters are not visible in member functions.
        let mut in_member = false;
        while let Some(a) = cur {
            match tree.k(a) {
                K::Block | K::File => {
                    let top = tree.k(a) == K::File;
                    let mut found = None;
                    for c in tree.children(a) {
                        if c >= child && !top {
                            break;
                        }
                        match tree.k(c) {
                            K::Property if named(c) => found = Some(c),
                            K::DestructuringDeclaration => {
                                if let Some(e) = tree.children(c).find(|&e| tree.k(e) == K::DestructuringEntry && named(e)) {
                                    found = Some(e);
                                }
                            }
                            _ => {}
                        }
                    }
                    if found.is_some() {
                        return found;
                    }
                }
                K::Fun | K::FunctionLiteral | K::SecondaryConstructor | K::PropertyAccessor | K::Catch => {
                    if let Some(p) = value_params(f, a).find(|&p| named(p)) {
                        return Some(p);
                    }
                    if tree.k(a) != K::FunctionLiteral && tree.k(a) != K::Catch {
                        in_member = true;
                    }
                }
                K::For => {
                    if let Some(p) = tree.children(a).find(|&c| tree.k(c) == K::ValueParameter && named(c)) {
                        return Some(p);
                    }
                }
                K::Class | K::ObjectDeclaration => {
                    if let Some(m) = members(f, a).find(|&m| tree.k(m) == K::Property && named(m)) {
                        return Some(m);
                    }
                    if let Some(ctor) = tree.child(a, K::PrimaryConstructor) {
                        if let Some(p) = value_params(f, ctor).find(|&p| named(p)) {
                            if !in_member || f.own_token(p, T::Val).is_some() || f.own_token(p, T::Var).is_some() {
                                return Some(p);
                            }
                        }
                    }
                    in_member = false;
                }
                _ => {}
            }
            child = a;
            cur = tree.parent_of(a);
        }
        None
    }

    /// The function of this file that an unqualified call at `at` names: a member of an enclosing
    /// class or a top-level function. `None` if the file has none, or more than one, by that name.
    pub fn resolve_fun(f: &KtFile, at: u32, name: &[u8]) -> Option<u32> {
        let tree = f.tree;
        let mut cur = tree.parent_of(at);
        while let Some(a) = cur {
            let scope = match tree.k(a) {
                K::Class | K::ObjectDeclaration => tree.child(a, K::ClassBody),
                K::File => Some(a),
                _ => None,
            };
            if let Some(s) = scope {
                let mut found = tree.children(s).filter(|&c| tree.k(c) == K::Fun && f.name(c) == Some(name));
                if let Some(first) = found.next() {
                    return if found.next().is_none() { Some(first) } else { None };
                }
            }
            cur = tree.parent_of(a);
        }
        None
    }

    /// Whether the file itself shows that an expression is of the class.
    pub fn has_type(f: &KtFile, e: u32, ty: &Ty, depth: u32) -> bool {
        if depth > 8 {
            return false;
        }
        let tree = f.tree;
        let e = deparenthesize(f, e);
        match tree.k(e) {
            K::Postfix => f.op_kind(e) == T::ExclExcl && tree.first_child(e).is_some_and(|c| has_type(f, c, ty, depth + 1)),
            K::Binary => {
                // `x ?: return`, `x ?: y`.
                if f.op_kind(e) != T::Elvis {
                    return false;
                }
                let (Some(l), Some(r)) = (tree.first_child(e), tree.last_child(e)) else { return false };
                has_type(f, l, ty, depth + 1) && (matches!(tree.k(r), K::Return | K::Throw | K::Break | K::Continue) || has_type(f, r, ty, depth + 1))
            }
            K::BinaryWithType => tree.child(e, K::TypeReference).is_some_and(|t| type_ref_is(f, t, ty)),
            K::Call => {
                let Some(callee) = callee_name(f, e) else { return false };
                if call_gives(f, e, callee, ty) {
                    return true;
                }
                // A constructor call, or a function of this file declared to return the class.
                if callee == ty.simple || imported(f, callee).is_some() {
                    if names(f, callee, ty) {
                        return true;
                    }
                }
                match resolve_fun(f, e, callee) {
                    Some(fun) => fun_returns(f, fun, ty, depth),
                    None => returned_by(f, e, callee, ty),
                }
            }
            K::DotQualified | K::SafeQualified => {
                let Some((recv, sel)) = qualified_parts(f, e) else { return false };
                match tree.k(sel) {
                    K::Call => {
                        let Some(callee) = callee_name(f, sel) else { return false };
                        if call_gives(f, sel, callee, ty) {
                            return true;
                        }
                        // `android.content.Intent(…)`.
                        if callee == ty.simple && ty.fq.len() > callee.len() && f.text(recv) == &ty.fq.as_bytes()[..ty.fq.len() - callee.len() - 1] {
                            return true;
                        }
                        if returned_by(f, sel, callee, ty) && !declares_fun(f, callee) {
                            return true;
                        }
                        // `Holder.prefs(context)`: a function of an object of this file.
                        if tree.k(recv) == K::NameRef {
                            if let Some(fun) = object_named(f, f.text(recv)).and_then(|o| member_fun(f, o, callee)) {
                                return fun_returns(f, fun, ty, depth);
                            }
                        }
                        let keeps_receiver = ty.fluent.contains(&callee)
                            // `apply { … }` and `also { … }` return their receiver.
                            || ((callee == b"apply" || callee == b"also") && tree.child(sel, K::LambdaArgument).is_some() && value_args(f, sel).next().is_none());
                        keeps_receiver && has_type(f, recv, ty, depth + 1)
                    }
                    K::NameRef if tree.k(recv) == K::This => name_has_type(f, sel, ty, depth),
                    _ => false,
                }
            }
            K::NameRef => name_has_type(f, e, ty, depth),
            _ => false,
        }
    }

    fn fun_returns(f: &KtFile, fun: u32, ty: &Ty, depth: u32) -> bool {
        match return_type(f, fun) {
            Some(t) => type_ref_is(f, t, ty),
            None => body_block(f, fun).is_none() && body_expression(f, fun).is_some_and(|b| has_type(f, b, ty, depth + 1)),
        }
    }

    fn returned_by(f: &KtFile, call: u32, callee: &[u8], ty: &Ty) -> bool {
        ty.returned_by.iter().any(|&(name, n)| name == callee && value_args(f, call).count() == n && f.tree.child(call, K::LambdaArgument).is_none())
    }

    /// Whether the file declares a function by this name anywhere.
    fn declares_fun(f: &KtFile, name: &[u8]) -> bool {
        (0..f.tree.len()).any(|n| f.tree.k(n) == K::Fun && f.name(n) == Some(name))
    }

    /// A top-level object of this file, by name.
    fn object_named(f: &KtFile, name: &[u8]) -> Option<u32> {
        f.tree.children(0).find(|&c| f.tree.k(c) == K::ObjectDeclaration && f.name(c) == Some(name))
    }

    /// The only member function of a class or object by this name.
    fn member_fun(f: &KtFile, class: u32, name: &[u8]) -> Option<u32> {
        let mut found = members(f, class).filter(|&m| f.tree.k(m) == K::Fun && f.name(m) == Some(name));
        let first = found.next()?;
        found.next().is_none().then_some(first)
    }

    /// `getSystemService(X::class.java)` and `getSystemService<X>()`.
    fn call_gives(f: &KtFile, call: u32, callee: &[u8], ty: &Ty) -> bool {
        if !ty.class_literal_calls.contains(&callee) {
            return false;
        }
        let tree = f.tree;
        if let Some(targs) = tree.child(call, K::TypeArgumentList) {
            return tree.descendants(targs).any(|t| tree.k(t) == K::TypeReference && tree.parent_of(t).is_some_and(|p| tree.k(p) == K::TypeProjection) && type_ref_is(f, t, ty));
        }
        value_args(f, call).any(|a| {
            let Some(x) = arg_expression(f, a) else { return false };
            // X::class.java
            tree.k(x) == K::DotQualified
                && tree.last_child(x).is_some_and(|j| f.text(j) == b"java")
                && tree.first_child(x).is_some_and(|c| tree.k(c) == K::ClassLiteral && tree.first_child(c).is_some_and(|n| names(f, f.text(n), ty)))
        })
    }

    fn name_has_type(f: &KtFile, name_ref: u32, ty: &Ty, depth: u32) -> bool {
        let Some(decl) = resolve_name(f, name_ref, f.text(name_ref)) else { return false };
        decl_has_type(f, decl, ty, depth)
    }

    /// Whether a declaration found by `resolve_name` is of the class: by its declared type, else
    /// by its initializer.
    pub fn decl_has_type(f: &KtFile, decl: u32, ty: &Ty, depth: u32) -> bool {
        if let Some(t) = declared_type(f, decl) {
            return type_ref_is(f, t, ty);
        }
        f.tree.k(decl) == K::Property && initializer(f, decl).is_some_and(|i| has_type(f, i, ty, depth + 1))
    }

    /// Whether a class or object of this file is the class `ty` names or extends it, directly or
    /// through other classes of the file.
    pub fn extends(f: &KtFile, class: u32, ty: &Ty, depth: u32) -> bool {
        let tree = f.tree;
        let Some(list) = tree.child(class, K::SuperTypeList) else { return false };
        for entry in tree.children(list) {
            let Some(t) = tree.child(entry, K::TypeReference) else { continue };
            let Some(name) = type_name(f, t) else { continue };
            if names(f, name, ty) {
                return true;
            }
            if depth < 8 && !name.contains(&b'.') && imported(f, name).is_none() {
                if let Some(base) = class_named(f, name) {
                    if base != class && extends(f, base, ty, depth + 1) {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// A top-level class of this file, by name.
    pub fn class_named(f: &KtFile, name: &[u8]) -> Option<u32> {
        f.tree.children(0).find(|&c| f.tree.k(c) == K::Class && f.name(c) == Some(name))
    }

    /// Whether an expression is a name declared in this file with the type of a class of this
    /// file that extends `ty`.
    pub fn has_subclass_type(f: &KtFile, e: u32, ty: &Ty) -> bool {
        if f.tree.k(e) != K::NameRef {
            return false;
        }
        let Some(decl) = resolve_name(f, e, f.text(e)) else { return false };
        let Some(t) = declared_type(f, decl) else { return false };
        let Some(name) = type_name(f, t) else { return false };
        !name.contains(&b'.') && imported(f, name).is_none() && class_named(f, name).is_some_and(|c| extends(f, c, ty, 0))
    }
}
