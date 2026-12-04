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
//! What lintel decides from source:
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
//!   (`0 as Int`) need resolution and are not evaluated: lintel does not report those.
//!
//! Not decided (lintel does not report): a class of the same name in the same package in
//! another file or behind a star import, or a type alias of a primitive array whose name ends in
//! `Array`. Java sources are not parsed by lintel; this port is for Kotlin (the detector only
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

/// Issues of this detector that lintel does not report, with the reason for each.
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
        &[K::Call]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let Some(callee) = callee_name(f, n) else { return };
        if !callee.ends_with(b"Array") || callee == b"Array" {
            return;
        }
        // The last value argument in source order must be a lambda.
        let Some(last) = last_argument(f, n) else { return };
        let Some(lambda) = arg_expression(f, last) else { return };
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
        if !resolves_to_kotlin_array(f, n, callee) {
            return;
        }
        let text = String::from_utf8_lossy(f.text(lambda));
        let msg = format!("This initialization lambda (`{text}`) is unnecessary and is less efficient");
        out.report(&UNNECESSARY_ARRAY_INIT, lambda, f.span(lambda).0, msg);
    }
}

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

/// Whether the constructor call `call`, with callee `callee`, is of one of the standard
/// library's primitive arrays.
fn resolves_to_kotlin_array(f: &KtFile, call: u32, callee: &[u8]) -> bool {
    // `kotlin.IntArray(…)`.
    if let Some(p) = f.tree.parent_of(call) {
        if f.tree.k(p) == K::DotQualified || f.tree.k(p) == K::SafeQualified {
            let Some((receiver, selector)) = qualified_parts(f, p) else { return false };
            if selector != call {
                return false;
            }
            return f.tree.k(p) == K::DotQualified && f.tree.k(receiver) == K::NameRef && f.text(receiver) == b"kotlin" && ARRAYS.contains(&callee);
        }
    }
    // An explicit import decides.
    for i in imports(f) {
        if !i.star && i.local_name() == callee {
            return i.path.strip_prefix(b"kotlin.").is_some_and(|c| ARRAYS.contains(&c));
        }
    }
    if !ARRAYS.contains(&callee) {
        return false;
    }
    // `import kotlin.IntArray as X` takes the simple name away.
    if imports(f).any(|i| !i.star && i.alias.is_some() && i.path.strip_prefix(b"kotlin.") == Some(callee)) {
        return false;
    }
    // A class of this name declared at the top of the file, or nested in a class around the call.
    let declares = |container: u32| {
        let kids: Box<dyn Iterator<Item = u32>> = if container == 0 { Box::new(f.tree.children(0)) } else { Box::new(members(f, container)) };
        kids.filter(|&d| matches!(f.tree.k(d), K::Class | K::ObjectDeclaration | K::TypeAlias)).any(|d| f.name(d) == Some(callee))
    };
    if declares(0) {
        return false;
    }
    let mut p = f.tree.parent_of(call);
    while let Some(a) = p {
        if matches!(f.tree.k(a), K::Class | K::ObjectDeclaration) && declares(a) {
            return false;
        }
        p = f.tree.parent_of(a);
    }
    true
}

/// A compile-time constant number.
#[derive(Clone, Copy, Debug)]
enum Num {
    I(i32),
    L(i64),
    F(f32),
    D(f64),
}

impl Num {
    fn is_zero(self) -> bool {
        match self {
            Num::I(v) => v == 0,
            Num::L(v) => v == 0,
            Num::F(v) => v == 0.0,
            Num::D(v) => v == 0.0,
        }
    }
    fn rank(self) -> u8 {
        match self {
            Num::I(_) => 0,
            Num::L(_) => 1,
            Num::F(_) => 2,
            Num::D(_) => 3,
        }
    }
    fn as_i64(self) -> i64 {
        match self {
            Num::I(v) => v as i64,
            Num::L(v) => v,
            Num::F(v) => v as i64,
            Num::D(v) => v as i64,
        }
    }
    fn as_f32(self) -> f32 {
        match self {
            Num::I(v) => v as f32,
            Num::L(v) => v as f32,
            Num::F(v) => v,
            Num::D(v) => v as f32,
        }
    }
    fn as_f64(self) -> f64 {
        match self {
            Num::I(v) => v as f64,
            Num::L(v) => v as f64,
            Num::F(v) => v as f64,
            Num::D(v) => v,
        }
    }
    fn to_int(self) -> i32 {
        match self {
            Num::I(v) => v,
            Num::L(v) => v as i32,
            // Kotlin's floating-point to integer conversions saturate, NaN gives 0: as Rust's.
            Num::F(v) => v as i32,
            Num::D(v) => v as i32,
        }
    }
}

/// Fold a constant expression as the compiler does, for the forms lintel can decide without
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
        K::Parenthesized | K::Annotated => eval(f, f.tree.last_child(n)?),
        K::Prefix => {
            let v = eval(f, f.tree.last_child(n)?)?;
            match f.op_kind(n) {
                T::Minus => Some(neg(v)),
                T::Plus => Some(v),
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
        K::DotQualified => {
            let (receiver, selector) = qualified_parts(f, n)?;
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

fn neg(v: Num) -> Num {
    match v {
        Num::I(x) => Num::I(x.wrapping_neg()),
        Num::L(x) => Num::L(x.wrapping_neg()),
        Num::F(x) => Num::F(-x),
        Num::D(x) => Num::D(-x),
    }
}

/// `v.name()`.
fn unary(name: &[u8], v: Num) -> Option<Num> {
    Some(match name {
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
        b"unaryMinus" => neg(v),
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
    match op {
        b"plus" | b"minus" | b"times" | b"div" | b"rem" => {}
        b"compareTo" => {
            let ord = if l.rank().max(r.rank()) >= 2 {
                l.as_f64().partial_cmp(&r.as_f64())?
            } else {
                l.as_i64().cmp(&r.as_i64())
            };
            return Some(Num::I(ord as i32));
        }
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
