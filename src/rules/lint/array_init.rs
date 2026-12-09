//! lint's `ArrayInitDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/ArrayInitDetector.kt`.
//! Issues:
//! - UnnecessaryArrayInit: Unnecessary array initialization (kotlin-syntactic)
//!
//! lint visits every constructor call whose callee, as written, ends in `Array` (but is not
//! `Array`) and that resolves to one of the Kotlin standard library's primitive array classes
//! (`kotlin.IntArray`, …). If the call's last value argument in source order is a lambda (a
//! function literal or an anonymous function, not a labeled, annotated or parenthesized one)
//! whose body is a single expression, or a single `return` of one, that evaluates to a
//! compile-time constant number equal to zero, it reports at the lambda:
//! "This initialization lambda (`<its text>`) is unnecessary and is less efficient".
//!
//! What greenlight decides from source:
//!
//! - the callee resolves to `kotlin.XArray` when it is spelled `kotlin.XArray(…)`; or it is an
//!   explicit import of one (also under an alias: `import kotlin.IntArray as Ints` makes `Ints`
//!   a match, the name only has to end in `Array`); or it is the plain name `XArray`, not
//!   imported from elsewhere, not hidden by an aliased import of `kotlin.XArray` (Kotlin then no
//!   longer gives the simple name) and not a class declared in this file (top level, or nested in
//!   a class around the call);
//! - the constant is evaluated the way the compiler folds constants, for numeric literals,
//!   parentheses, annotations, unary `-` / `+`, the arithmetic operators, the bitwise infix
//!   functions, `.toInt()`-style conversions and the operator functions called by name
//!   (`0.plus(0)`). Constants lint folds through declarations (`{ ZERO }` with a `const val`,
//!   `Int.MIN_VALUE * 0`), characters and strings (`'a'.code - 97`, `"".length`) and casts
//!   (`0 as Int`) need resolution and are not evaluated: greenlight does not report those.
//!
//! The plain name is looked up as Kotlin does: a class or function of that name declared before
//! the call in a block around it, or in a class around it or its companion object, or at the top
//! level of the package (any file: decided in `finish`), is not the library's array. A star
//! import's class of that name is not preferred to the built-in one (measured).
//!
//! Not decided (greenlight does not report): a type alias of a primitive array whose name ends in
//! `Array`, or a declaration of the package named like one but not applicable to the call (lint
//! then resolves the call to the library's array). Java sources are not parsed by greenlight; this port is for Kotlin (the detector only
//! looks at Kotlin calls anyway).

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static UNNECESSARY_ARRAY_INIT: RuleMeta = RuleMeta {
    id: "UnnecessaryArrayInit",
    origin: Origin::Lint,
    set: "Performance",
    default_active: true,
    severity: Severity::Info,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&UNNECESSARY_ARRAY_INIT];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

/// The standard library's array classes whose constructor takes an `init` lambda.
const ARRAYS: [&[u8]; 8] = [b"IntArray", b"LongArray", b"ShortArray", b"ByteArray", b"FloatArray", b"DoubleArray", b"CharArray", b"BooleanArray"];

#[derive(Default)]
pub struct Check;

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Call, K::Class, K::ObjectDeclaration, K::TypeAlias, K::Fun]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if f.tree.k(n) != K::Call {
            // A top-level declaration named like a primitive array: in its package it is what
            // the plain name stands for, not the standard library's class.
            if f.tree.parent_of(n).is_some_and(|p| f.tree.k(p) == K::File) {
                if let Some(name) = f.name(n).filter(|name| ARRAYS.contains(name)) {
                    out.fact(DECL, n, f.span(n).0, name, package_name(f), b"", 0);
                }
            }
            return;
        }
        let Some(callee) = callee_name(f, n) else { return };
        if !callee.ends_with(b"Array") || callee == b"Array" {
            return;
        }
        // The last value argument in source order must be a lambda.
        let Some(last) = last_argument(f, n) else { return };
        let Some(mut lambda) = arg_expression(f, last) else { return };
        // UAST drops a function literal's annotations (`@A { 0 }` is reported at the `{`,
        // measured); a labeled one is not a lambda to it.
        while f.tree.k(lambda) == K::Annotated {
            let Some(inner) = f.tree.last_child(lambda) else { return };
            lambda = inner;
        }
        let body = match f.tree.k(lambda) {
            K::Lambda => Body::Block(f.tree.child(f.tree.child(lambda, K::FunctionLiteral).unwrap_or(lambda), K::Block)),
            K::Fun if f.name_node(lambda).is_none() => match f.tree.child(lambda, K::Block) {
                Some(b) => Body::Block(Some(b)),
                None => match body_expression(f, lambda) {
                    Some(e) => Body::Expr(e),
                    None => return,
                },
            },
            _ => return,
        };
        let value = match body {
            Body::Expr(e) => e,
            Body::Block(b) => {
                let Some(b) = b else { return };
                let mut it = statements(f, b);
                let (Some(only), None) = (it.next(), it.next()) else { return };
                if f.tree.k(only) == K::Return {
                    match f.tree.children(only).find(|&c| f.tree.k(c) != K::LabelQualifier) {
                        Some(e) => e,
                        None => return,
                    }
                } else {
                    only
                }
            }
        };
        if !matches!(eval(f, value), Some(v) if v.is_zero()) {
            return;
        }
        let text = f.text(lambda);
        match resolves_to_kotlin_array(f, n, callee) {
            Resolved::No => {}
            Resolved::Yes => {
                let text = String::from_utf8_lossy(text);
                out.report(&UNNECESSARY_ARRAY_INIT, lambda, f.span(lambda).0, format!("This initialization lambda (`{text}`) is unnecessary and is less efficient"));
            }
            Resolved::UnlessPackageDeclares => out.fact(CANDIDATE, lambda, f.span(lambda).0, callee, package_name(f), text, 0),
        }
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        let candidates = p.own(CANDIDATE);
        if candidates.is_empty() {
            return;
        }
        let decls: std::collections::HashSet<(&[u8], &[u8])> = p.own(DECL).iter().map(|d| (p.s(d.a), p.s(d.b))).collect();
        for c in candidates {
            if decls.contains(&(p.s(c.a), p.s(c.b))) {
                continue;
            }
            out.report(&UNNECESSARY_ARRAY_INIT, c, format!("This initialization lambda (`{}`) is unnecessary and is less efficient", p.str(c.c)));
        }
    }
}

// Facts.
/// A finding, unless its package declares a class or function of the name: a = the callee,
/// b = the file's package, c = the lambda's text.
const CANDIDATE: u16 = 1;
/// A top-level class, object, type alias or function named like a primitive array: a = the name,
/// b = the package.
const DECL: u16 = 2;

enum Body {
    Block(Option<u32>),
    Expr(u32),
}

/// The call's last value argument in source order: a trailing lambda, else the last one in
/// parentheses.
fn last_argument(f: &KtFile, call: u32) -> Option<u32> {
    let mut last = None;
    for c in f.tree.children(call) {
        match f.tree.k(c) {
            K::ValueArgumentList => {
                if let Some(a) = f.tree.children(c).filter(|&a| f.tree.k(a) == K::ValueArgument).last() {
                    last = Some(a);
                }
            }
            K::LambdaArgument => last = Some(c),
            _ => {}
        }
    }
    last
}

enum Resolved {
    No,
    Yes,
    /// The standard library's class, unless the file's package declares one of the name: lint
    /// resolves the call, greenlight decides in `finish`.
    UnlessPackageDeclares,
}

/// Whether the constructor call `call`, with callee `callee`, is of one of the standard
/// library's primitive arrays, the way Kotlin resolves the name: declarations of blocks and
/// classes around the call, then explicit imports, then the package, then the default imports
/// (a primitive array is a built-in class: it is preferred to a star import's, measured).
fn resolves_to_kotlin_array(f: &KtFile, call: u32, callee: &[u8]) -> Resolved {
    // `kotlin.IntArray(…)`.
    if let Some(p) = f.tree.parent_of(call) {
        if f.tree.k(p) == K::DotQualified || f.tree.k(p) == K::SafeQualified {
            let Some((receiver, selector)) = qualified_parts(f, p) else { return Resolved::No };
            if selector != call {
                return Resolved::No;
            }
            let yes = f.tree.k(p) == K::DotQualified && f.tree.k(receiver) == K::NameRef && f.text(receiver) == b"kotlin" && ARRAYS.contains(&callee);
            return if yes { Resolved::Yes } else { Resolved::No };
        }
    }
    // A class or function of this name declared in a block around the call (before it), or in a
    // class around it (a member function is called on the implicit receiver), or in that class's
    // companion object.
    let named = |d: u32| matches!(f.tree.k(d), K::Class | K::ObjectDeclaration | K::TypeAlias | K::Fun) && f.name(d) == Some(callee);
    let mut child = call;
    let mut p = f.tree.parent_of(call);
    while let Some(a) = p {
        match f.tree.k(a) {
            K::Block => {
                if f.tree.children(a).take_while(|&s| s != child).any(named) {
                    return Resolved::No;
                }
            }
            K::Class | K::ObjectDeclaration => {
                let companion = |m: u32| f.tree.k(m) == K::ObjectDeclaration && f.has_modifier(m, Soft::Companion);
                if members(f, a).any(named) || members(f, a).filter(|&m| companion(m)).any(|c| members(f, c).any(named)) {
                    return Resolved::No;
                }
            }
            _ => {}
        }
        child = a;
        p = f.tree.parent_of(a);
    }
    // An explicit import decides.
    for i in imports(f) {
        if !i.star && i.local_name() == callee {
            let yes = i.path.strip_prefix(b"kotlin.").is_some_and(|c| ARRAYS.contains(&c));
            return if yes { Resolved::Yes } else { Resolved::No };
        }
    }
    if !ARRAYS.contains(&callee) {
        return Resolved::No;
    }
    // `import kotlin.IntArray as X` takes the simple name away.
    if imports(f).any(|i| !i.star && i.alias.is_some() && i.path.strip_prefix(b"kotlin.") == Some(callee)) {
        return Resolved::No;
    }
    // A top-level declaration of this file, or of another file of the package.
    if f.tree.children(0).any(named) {
        return Resolved::No;
    }
    Resolved::UnlessPackageDeclares
}

/// A compile-time constant number.
#[derive(Clone, Copy, Debug)]
enum Num {
    I(i32),
    L(i64),
    F(f32),
    D(f64),
    /// A `Char`: not a number, but `'a' - 'a'` and `c.code` are.
    C(u16),
}

impl Num {
    fn is_zero(self) -> bool {
        match self {
            Num::I(v) => v == 0,
            Num::L(v) => v == 0,
            Num::F(v) => v == 0.0,
            Num::D(v) => v == 0.0,
            Num::C(_) => false,
        }
    }
    fn rank(self) -> u8 {
        match self {
            Num::I(_) => 0,
            Num::L(_) => 1,
            Num::F(_) => 2,
            Num::D(_) => 3,
            Num::C(_) => 4,
        }
    }
    fn as_i64(self) -> i64 {
        match self {
            Num::I(v) => v as i64,
            Num::L(v) => v,
            Num::F(v) => v as i64,
            Num::D(v) => v as i64,
            Num::C(v) => v as i64,
        }
    }
    fn as_f32(self) -> f32 {
        match self {
            Num::I(v) => v as f32,
            Num::L(v) => v as f32,
            Num::F(v) => v,
            Num::D(v) => v as f32,
            Num::C(v) => v as f32,
        }
    }
    fn as_f64(self) -> f64 {
        match self {
            Num::I(v) => v as f64,
            Num::L(v) => v as f64,
            Num::F(v) => v as f64,
            Num::D(v) => v,
            Num::C(v) => v as f64,
        }
    }
    fn to_int(self) -> i32 {
        match self {
            Num::I(v) => v,
            Num::L(v) => v as i32,
            // Kotlin's floating-point to integer conversions saturate, NaN gives 0: as Rust's.
            Num::F(v) => v as i32,
            Num::D(v) => v as i32,
            Num::C(v) => v as i32,
        }
    }
}

/// Fold a constant expression as the compiler does, for the forms greenlight can decide without
/// resolving names.
fn eval(f: &KtFile, n: u32) -> Option<Num> {
    match f.tree.k(n) {
        K::IntConst => {
            let t = f.text(n);
            let hex = t.len() > 1 && (t[1] == b'x' || t[1] == b'X');
            if !hex && matches!(t.last(), Some(b'f' | b'F')) {
                float_literal(t)
            } else {
                int_literal(t)
            }
        }
        K::FloatConst => float_literal(f.text(n)),
        K::CharConst => char_literal(f.text(n)).map(Num::C),
        K::Parenthesized | K::Annotated => eval(f, f.tree.last_child(n)?),
        K::Prefix => {
            let operand = f.tree.last_child(n)?;
            // An integer literal's type is chosen after its sign: `-2147483648` is an `Int`
            // (`-2147483648 + -2147483648` is 0, measured).
            if f.op_kind(n) == T::Minus && f.tree.k(operand) == K::IntConst {
                if let Some(Num::L(v)) = eval(f, operand) {
                    let t = f.text(operand);
                    if v == 1 << 31 && !matches!(t.last(), Some(b'L')) {
                        return Some(Num::I(i32::MIN));
                    }
                }
            }
            let v = eval(f, operand)?;
            match f.op_kind(n) {
                T::Minus => neg(v),
                T::Plus if !matches!(v, Num::C(_)) => Some(v),
                _ => None,
            }
        }
        K::Binary => {
            let l = eval(f, f.tree.first_child(n)?)?;
            let r = eval(f, f.tree.last_child(n)?)?;
            let op: &[u8] = match f.op_kind(n) {
                T::Plus => b"plus",
                T::Minus => b"minus",
                T::Mul => b"times",
                T::Div => b"div",
                T::Perc => b"rem",
                T::Ident => f.op_text(n),
                _ => return None,
            };
            binary(op, l, r)
        }
        K::BinaryWithType => {
            // `0 as Int`: a cast to the value's own type.
            let v = eval(f, f.tree.first_child(n)?)?;
            if f.tree.child(n, K::OperationRef).map(|o| f.text(o)) != Some(b"as") {
                return None;
            }
            let ty = f.tree.child(f.tree.child(n, K::TypeReference)?, K::UserType)?;
            if f.tree.child(ty, K::UserType).is_some() || f.tree.child(ty, K::TypeArgumentList).is_some() {
                return None;
            }
            let name = f.text(f.tree.child(ty, K::NameRef)?);
            let same = matches!((v, name), (Num::I(_), b"Int") | (Num::L(_), b"Long") | (Num::F(_), b"Float") | (Num::D(_), b"Double") | (Num::C(_), b"Char"));
            same.then_some(v)
        }
        K::DotQualified => {
            let (receiver, selector) = qualified_parts(f, n)?;
            if f.tree.k(selector) == K::NameRef {
                return match (eval(f, receiver)?, f.text(selector)) {
                    (Num::C(c), b"code") => Some(Num::I(c as i32)),
                    _ => None,
                };
            }
            if f.tree.k(selector) != K::Call || f.tree.child(selector, K::LambdaArgument).is_some() || f.tree.child(selector, K::TypeArgumentList).is_some() {
                return None;
            }
            let name = callee_name(f, selector)?;
            let v = eval(f, receiver)?;
            let mut args = value_args(f, selector);
            match (args.next(), args.next()) {
                (None, _) => unary(name, v),
                (Some(a), None) if !is_named_arg(f, a) && f.tree.child(a, K::ValueArgumentName).is_none() => {
                    let e = arg_expression(f, a)?;
                    if f.text(a).first() == Some(&b'*') {
                        return None;
                    }
                    binary(name, v, eval(f, e)?)
                }
                _ => None,
            }
        }
        _ => None,
    }
}

fn neg(v: Num) -> Option<Num> {
    Some(match v {
        Num::I(x) => Num::I(x.wrapping_neg()),
        Num::L(x) => Num::L(x.wrapping_neg()),
        Num::F(x) => Num::F(-x),
        Num::D(x) => Num::D(-x),
        Num::C(_) => return None,
    })
}

/// `v.name()`.
fn unary(name: &[u8], v: Num) -> Option<Num> {
    if let Num::C(_) = v {
        return None;
    }
    Some(match name {
        b"toChar" => Num::C(v.to_int() as u16),
        b"toInt" => Num::I(v.to_int()),
        b"toLong" => Num::L(match v {
            Num::F(x) => x as i64,
            Num::D(x) => x as i64,
            _ => v.as_i64(),
        }),
        b"toShort" => Num::I(v.to_int() as i16 as i32),
        b"toByte" => Num::I(v.to_int() as i8 as i32),
        b"toFloat" => Num::F(v.as_f32()),
        b"toDouble" => Num::D(v.as_f64()),
        b"unaryMinus" => neg(v)?,
        b"unaryPlus" => v,
        b"inv" => match v {
            Num::I(x) => Num::I(!x),
            Num::L(x) => Num::L(!x),
            _ => return None,
        },
        _ => return None,
    })
}

/// `l op r`, with Kotlin's numeric promotion.
fn binary(op: &[u8], l: Num, r: Num) -> Option<Num> {
    if let (Num::C(_), _) | (_, Num::C(_)) = (l, r) {
        return char_binary(op, l, r);
    }
    match op {
        b"plus" | b"minus" | b"times" | b"div" | b"rem" => {}
        b"compareTo" => {
            let ord = if l.rank().max(r.rank()) >= 2 {
                java_compare(l.as_f64(), r.as_f64())
            } else {
                l.as_i64().cmp(&r.as_i64())
            };
            return Some(Num::I(ord as i32));
        }
        b"mod" | b"floorDiv" => return floor_op(op, l, r),
        b"shl" | b"shr" | b"ushr" | b"and" | b"or" | b"xor" => {
            return match (l, r) {
                (Num::I(a), Num::I(b)) => Some(Num::I(match op {
                    b"shl" => a.wrapping_shl(b as u32),
                    b"shr" => a.wrapping_shr(b as u32),
                    b"ushr" => (a as u32).wrapping_shr(b as u32) as i32,
                    b"and" => a & b,
                    b"or" => a | b,
                    _ => a ^ b,
                })),
                (Num::L(a), Num::I(b)) if matches!(op, b"shl" | b"shr" | b"ushr") => Some(Num::L(match op {
                    b"shl" => a.wrapping_shl(b as u32),
                    b"shr" => a.wrapping_shr(b as u32),
                    _ => (a as u64).wrapping_shr(b as u32) as i64,
                })),
                (Num::L(a), Num::L(b)) if matches!(op, b"and" | b"or" | b"xor") => Some(Num::L(match op {
                    b"and" => a & b,
                    b"or" => a | b,
                    _ => a ^ b,
                })),
                _ => None,
            };
        }
        _ => return None,
    }
    Some(match l.rank().max(r.rank()) {
        3 => {
            let (a, b) = (l.as_f64(), r.as_f64());
            Num::D(match op {
                b"plus" => a + b,
                b"minus" => a - b,
                b"times" => a * b,
                b"div" => a / b,
                _ => a % b,
            })
        }
        2 => {
            let (a, b) = (l.as_f32(), r.as_f32());
            Num::F(match op {
                b"plus" => a + b,
                b"minus" => a - b,
                b"times" => a * b,
                b"div" => a / b,
                _ => a % b,
            })
        }
        1 => {
            let (a, b) = (l.as_i64(), r.as_i64());
            Num::L(match op {
                b"plus" => a.wrapping_add(b),
                b"minus" => a.wrapping_sub(b),
                b"times" => a.wrapping_mul(b),
                // Division by zero is not a constant.
                b"div" => a.checked_div(b).or_else(|| (b == -1).then(|| a.wrapping_neg()))?,
                _ => a.checked_rem(b).or_else(|| (b == -1).then_some(0))?,
            })
        }
        _ => {
            let (a, b) = (l.to_int(), r.to_int());
            Num::I(match op {
                b"plus" => a.wrapping_add(b),
                b"minus" => a.wrapping_sub(b),
                b"times" => a.wrapping_mul(b),
                b"div" => a.checked_div(b).or_else(|| (b == -1).then(|| a.wrapping_neg()))?,
                _ => a.checked_rem(b).or_else(|| (b == -1).then_some(0))?,
            })
        }
    })
}

/// `Double.compare` / `Float.compare`: `-0.0` is below `0.0`, and NaN equals itself and is
/// above everything (`0.0.compareTo(-0.0)` is 1, measured).
fn java_compare(a: f64, b: f64) -> std::cmp::Ordering {
    use std::cmp::Ordering::*;
    match (a.is_nan(), b.is_nan()) {
        (true, true) => Equal,
        (true, false) => Greater,
        (false, true) => Less,
        _ if a < b => Less,
        _ if a > b => Greater,
        _ => b.is_sign_negative().cmp(&a.is_sign_negative()),
    }
}

/// `mod` and `floorDiv`: the result of `mod` has the divisor's type, that of `floorDiv` the wider
/// of the two (`floorDiv` is for integers only).
fn floor_op(op: &[u8], l: Num, r: Num) -> Option<Num> {
    let float = l.rank().max(r.rank()) >= 2;
    if float {
        if op != b"mod" {
            return None;
        }
        let m = |a: f64, b: f64| {
            let x = a % b;
            if x != 0.0 && (x < 0.0) != (b < 0.0) {
                x + b
            } else {
                x
            }
        };
        return Some(if l.rank() == 3 || r.rank() == 3 { Num::D(m(l.as_f64(), r.as_f64())) } else { Num::F(m(l.as_f32() as f64, r.as_f32() as f64) as f32) });
    }
    let (a, b) = (l.as_i64(), r.as_i64());
    if b == 0 {
        return None;
    }
    let long = l.rank() == 1 || r.rank() == 1;
    if op == b"mod" {
        let x = a.wrapping_rem(b);
        let x = if x != 0 && (x < 0) != (b < 0) { x + b } else { x };
        return Some(if r.rank() == 1 { Num::L(x) } else { Num::I(x as i32) });
    }
    if long {
        let q = a.wrapping_div(b);
        let q = if (a % b != 0) && ((a < 0) != (b < 0)) { q - 1 } else { q };
        Some(Num::L(q))
    } else {
        let (a, b) = (a as i32, b as i32);
        let q = a.wrapping_div(b);
        let q = if (a.wrapping_rem(b) != 0) && ((a < 0) != (b < 0)) { q - 1 } else { q };
        Some(Num::I(q))
    }
}

/// Arithmetic with a `Char`: `Char - Char` is an `Int`, `Char ± Int` a `Char`.
fn char_binary(op: &[u8], l: Num, r: Num) -> Option<Num> {
    match (l, r, op) {
        (Num::C(a), Num::C(b), b"minus") => Some(Num::I(a as i32 - b as i32)),
        (Num::C(a), Num::C(b), b"compareTo") => Some(Num::I((a as i32 - b as i32).signum())),
        (Num::C(a), Num::I(b), b"plus") => Some(Num::C((a as i32).wrapping_add(b) as u16)),
        (Num::C(a), Num::I(b), b"minus") => Some(Num::C((a as i32).wrapping_sub(b) as u16)),
        _ => None,
    }
}

/// A Kotlin character literal: one UTF-16 unit, or an escape.
fn char_literal(t: &[u8]) -> Option<u16> {
    let inner = t.strip_prefix(b"'")?.strip_suffix(b"'")?;
    match inner {
        [b'\\', b'u', hex @ ..] if hex.len() == 4 => u16::from_str_radix(std::str::from_utf8(hex).ok()?, 16).ok(),
        [b'\\', c] => Some(match c {
            b't' => 9,
            b'b' => 8,
            b'n' => 10,
            b'r' => 13,
            b'\'' | b'"' | b'\\' | b'$' => *c as u16,
            _ => return None,
        }),
        _ => {
            let s = std::str::from_utf8(inner).ok()?;
            let mut chars = s.chars();
            let (Some(c), None) = (chars.next(), chars.next()) else { return None };
            u16::try_from(c as u32).ok()
        }
    }
}

/// A Kotlin integer literal: decimal (no leading zero), `0x`, `0b`, `_` separators, an `L`
/// suffix. Unsigned literals (`u`) are not numbers here. Out of `Int` range, it is a `Long`.
fn int_literal(t: &[u8]) -> Option<Num> {
    let (t, long) = match t.strip_suffix(b"L") {
        Some(s) => (s, true),
        None => (t, false),
    };
    let (digits, radix) = if let Some(s) = t.strip_prefix(b"0x").or_else(|| t.strip_prefix(b"0X")) {
        (s, 16)
    } else if let Some(s) = t.strip_prefix(b"0b").or_else(|| t.strip_prefix(b"0B")) {
        (s, 2)
    } else {
        if t.len() > 1 && t[0] == b'0' {
            return None;
        }
        (t, 10)
    };
    if digits.is_empty() || digits[0] == b'_' || digits[digits.len() - 1] == b'_' {
        return None;
    }
    let mut v: u64 = 0;
    for &c in digits {
        if c == b'_' {
            continue;
        }
        let d = (c as char).to_digit(radix)? as u64;
        v = v.checked_mul(radix as u64)?.checked_add(d)?;
    }
    if long {
        return Some(Num::L(v as i64));
    }
    if v <= i32::MAX as u64 {
        Some(Num::I(v as i32))
    } else {
        Some(Num::L(v as i64))
    }
}

/// A Kotlin floating-point literal; an `f` / `F` suffix makes it a `Float`.
fn float_literal(t: &[u8]) -> Option<Num> {
    let (t, float) = match t.last() {
        Some(b'f' | b'F') => (&t[..t.len() - 1], true),
        _ => (t, false),
    };
    let s: String = t.iter().filter(|&&c| c != b'_').map(|&c| c as char).collect();
    if float {
        s.parse::<f32>().ok().map(Num::F)
    } else {
        s.parse::<f64>().ok().map(Num::D)
    }
}
