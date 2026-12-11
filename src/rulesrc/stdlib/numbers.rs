//! Numbers: conversions, `coerce*`, `compareTo`, ranges (`until`, `downTo`, `step`, `rangeTo`),
//! `toIntOrNull`, `minOf` / `maxOf`, and `Double.toString` as Java prints it. `Int` arithmetic
//! itself is the evaluator's (32-bit wrapping); only what Kotlin spells as a function is here.

use super::util::*;
use super::{ext, mem, prop, top, ok, COMPARISONS, KOTLIN};
use crate::rulesrc::allow::{Args, BuiltinClass as B, Host, Table};
use crate::rulesrc::value::{IntRange, Res, Value};
use std::cmp::Ordering;

/// `Double.toString()` (`java.lang.Double.toString`: the shortest digits that round-trip; decimal
/// notation from 1e-3 up to 1e7, else computerized scientific notation).
pub fn double_to_string(d: f64) -> String {
    if d.is_nan() {
        return "NaN".into();
    }
    if d.is_infinite() {
        return if d > 0.0 { "Infinity".into() } else { "-Infinity".into() };
    }
    if d == 0.0 {
        return if d.is_sign_negative() { "-0.0".into() } else { "0.0".into() };
    }
    let sci = format!("{:e}", d.abs());
    let (mant, exp) = sci.split_once('e').unwrap_or((&sci, "0"));
    let exp: i32 = exp.parse().unwrap_or(0);
    let digits: String = mant.chars().filter(|c| *c != '.').collect();
    let sign = if d < 0.0 { "-" } else { "" };
    let a = d.abs();
    if (1e-3..1e7).contains(&a) {
        let n = digits.len() as i32;
        if exp >= 0 {
            let int_len = exp + 1;
            if n <= int_len {
                format!("{sign}{digits}{}.0", "0".repeat((int_len - n) as usize))
            } else {
                format!("{sign}{}.{}", &digits[..int_len as usize], &digits[int_len as usize..])
            }
        } else {
            format!("{sign}0.{}{digits}", "0".repeat((-exp - 1) as usize))
        }
    } else {
        let frac = if digits.len() > 1 { &digits[1..] } else { "0" };
        format!("{sign}{}.{frac}E{exp}", &digits[..1])
    }
}

/// `Int` or `Long` from a number value, as `i64` plus whether it was an `Int`.
fn whole(h: &dyn Host, v: &Value, what: &str) -> Res<(i64, bool)> {
    match v {
        Value::Int(i) => Ok((*i as i64, true)),
        Value::Long(l) => Ok((*l, false)),
        Value::Null => Err(npe(h, what)),
        _ => Err(unsup(h, format!("{what}: expected an Int or Long"))),
    }
}

fn of_kind(v: i64, is_int: bool) -> Value {
    if is_int {
        Value::Int(v as i32)
    } else {
        Value::Long(v)
    }
}

fn to_int(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let v = this(h, &a, "toInt")?;
    Ok(Value::Int(match v {
        Value::Int(i) => *i,
        Value::Long(l) => *l as i32,
        Value::Double(d) => {
            if d.is_nan() {
                0
            } else {
                *d as i32
            }
        }
        Value::Char(c) => *c as i32,
        _ => return Err(unsup(h, "toInt: expected a number")),
    }))
}

fn to_long(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let v = this(h, &a, "toLong")?;
    Ok(Value::Long(match v {
        Value::Int(i) => *i as i64,
        Value::Long(l) => *l,
        Value::Double(d) => {
            if d.is_nan() {
                0
            } else {
                *d as i64
            }
        }
        _ => return Err(unsup(h, "toLong: expected a number")),
    }))
}

fn to_double(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let v = this(h, &a, "toDouble")?;
    Ok(Value::Double(match v {
        Value::Int(i) => *i as f64,
        Value::Long(l) => *l as f64,
        Value::Double(d) => *d,
        _ => return Err(unsup(h, "toDouble: expected a number")),
    }))
}

fn num_cmp(h: &mut dyn Host, a: &Value, b: &Value) -> Res<Ordering> {
    match (a, b) {
        (Value::Int(x), Value::Int(y)) => Ok(x.cmp(y)),
        (Value::Long(x), Value::Long(y)) => Ok(x.cmp(y)),
        (Value::Int(x), Value::Long(y)) => Ok((*x as i64).cmp(y)),
        (Value::Long(x), Value::Int(y)) => Ok(x.cmp(&(*y as i64))),
        (Value::Double(x), Value::Double(y)) => Ok(x.total_cmp(y)),
        _ => h.compare(a, b),
    }
}

fn coerce_at_least(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let (x, y) = (this(h, &a, "coerceAtLeast")?.clone(), need(h, &a, 0, "coerceAtLeast")?.clone());
    if num_cmp(h, &x, &y)? == Ordering::Less {
        Ok(y)
    } else {
        Ok(x)
    }
}

fn coerce_at_most(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let (x, y) = (this(h, &a, "coerceAtMost")?.clone(), need(h, &a, 0, "coerceAtMost")?.clone());
    if num_cmp(h, &x, &y)? == Ordering::Greater {
        Ok(y)
    } else {
        Ok(x)
    }
}

fn coerce_in(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let x = this(h, &a, "coerceIn")?.clone();
    let (lo, hi) = (need(h, &a, 0, "coerceIn")?.clone(), need(h, &a, 1, "coerceIn")?.clone());
    if num_cmp(h, &lo, &hi)? == Ordering::Greater {
        return Err(exc(h, "IllegalArgumentException", "Cannot coerce value to an empty range"));
    }
    if num_cmp(h, &x, &lo)? == Ordering::Less {
        return Ok(lo);
    }
    if num_cmp(h, &x, &hi)? == Ordering::Greater {
        return Ok(hi);
    }
    Ok(x)
}

/// Java's `String.compareTo`: the difference of the first differing units, else of the lengths.
pub fn java_compare_strings(a: &crate::rulesrc::value::KStr, b: &crate::rulesrc::value::KStr) -> i32 {
    let (x, y) = (a.units(), b.units());
    let n = x.len().min(y.len());
    for i in 0..n {
        if x[i] != y[i] {
            return x[i] as i32 - y[i] as i32;
        }
    }
    x.len() as i32 - y.len() as i32
}

fn compare_to(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let x = this(h, &a, "compareTo")?.clone();
    let y = need(h, &a, 0, "compareTo")?.clone();
    Ok(Value::Int(match (&x, &y) {
        (Value::Str(p), Value::Str(q)) => java_compare_strings(p, q),
        // `Char.compareTo(Char)` is `Intrinsics.compare`: -1, 0 or 1 (only String differs by the unit difference).
        (Value::Char(p), Value::Char(q)) => (*p as i32 - *q as i32).signum(),
        (Value::Bool(p), Value::Bool(q)) => (*p as i32) - (*q as i32),
        _ => match num_cmp(h, &x, &y)? {
            Ordering::Less => -1,
            Ordering::Equal => 0,
            Ordering::Greater => 1,
        },
    }))
}

/// `Int.until`, `rangeTo`, `downTo`: ranges of `Int`.
fn until(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let x = int(h, this(h, &a, "until")?, "until")?;
    let y = int(h, need(h, &a, 0, "until")?, "until")?;
    if y == i32::MIN {
        return Ok(Value::Range(IntRange { first: x, last: x, step: -1 }.empty()));
    }
    Ok(Value::Range(IntRange { first: x, last: y - 1, step: 1 }))
}

trait Empty {
    fn empty(self) -> IntRange;
}

impl Empty for IntRange {
    /// An empty progression that still prints as Kotlin prints it (`1..0`).
    fn empty(self) -> IntRange {
        IntRange { first: 1, last: 0, step: 1 }
    }
}

fn range_to(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let x = int(h, this(h, &a, "rangeTo")?, "rangeTo")?;
    let y = int(h, need(h, &a, 0, "rangeTo")?, "rangeTo")?;
    Ok(Value::Range(IntRange { first: x, last: y, step: 1 }))
}

fn down_to(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let x = int(h, this(h, &a, "downTo")?, "downTo")?;
    let y = int(h, need(h, &a, 0, "downTo")?, "downTo")?;
    Ok(Value::Range(IntRange { first: x, last: y, step: -1 }))
}

/// The last element of the progression `first, first+step, ...` that does not pass `last`
/// (Kotlin's `getProgressionLastElement`).
fn progression_last(first: i32, last: i32, step: i32) -> i32 {
    let (f, l, s) = (first as i64, last as i64, step as i64);
    if s > 0 {
        if f >= l {
            return last;
        }
        (l - ((l - f) % s + s) % s) as i32
    } else {
        if f <= l {
            return last;
        }
        (l + ((f - l) % (-s) + (-s)) % (-s)) as i32
    }
}

fn step(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let Value::Range(r) = this(h, &a, "step")? else { return Err(unsup(h, "step: not an IntRange")) };
    let n = int(h, need(h, &a, 0, "step")?, "step")?;
    if n <= 0 {
        return Err(exc(h, "IllegalArgumentException", format!("Step must be positive, was: {n}.")));
    }
    let s = if r.step > 0 { n } else { -n };
    Ok(Value::Range(IntRange { first: r.first, last: progression_last(r.first, r.last, s), step: s }))
}

fn range_reversed(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let Value::Range(r) = this(h, &a, "reversed")? else { return Err(unsup(h, "reversed: not an IntRange")) };
    Ok(Value::Range(IntRange { first: r.last, last: r.first, step: -r.step }))
}

fn range_first(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let Value::Range(r) = this(h, &a, "first")? else { return Err(unsup(h, "first: not an IntRange")) };
    Ok(Value::Int(r.first))
}

fn range_last(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let Value::Range(r) = this(h, &a, "last")? else { return Err(unsup(h, "last: not an IntRange")) };
    Ok(Value::Int(r.last))
}

fn range_step(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let Value::Range(r) = this(h, &a, "step")? else { return Err(unsup(h, "step: not an IntRange")) };
    Ok(Value::Int(r.step))
}

fn range_contains(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let Value::Range(r) = this(h, &a, "contains")? else { return Err(unsup(h, "contains: not an IntRange")) };
    let x = match need(h, &a, 0, "contains")? {
        Value::Int(i) => *i as i64,
        _ => return Err(unsup(h, "contains: IntRange of a non-Int")),
    };
    let (f, l, st) = (r.first as i64, r.last as i64, r.step as i64);
    Ok(Value::Bool(if st > 0 { x >= f && x <= l && (x - f) % st == 0 } else { x <= f && x >= l && (f - x) % (-st) == 0 }))
}

fn range_is_empty(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let Value::Range(r) = this(h, &a, "isEmpty")? else { return Err(unsup(h, "isEmpty: not an IntRange")) };
    Ok(Value::Bool(range_len(r) == 0))
}

fn to_char(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let i = int(h, this(h, &a, "toChar")?, "toChar")?;
    Ok(Value::Char(i as u16))
}

// --- String -> number ------------------------------------------------------------------------

/// Kotlin's `String.toIntOrNull()` / `toLongOrNull()` (radix 10): `None` for a string that is not
/// a number in range; `Err` for a non-ASCII digit (`Character.digit` accepts those; not modelled).
fn parse_whole(h: &dyn Host, k: &crate::rulesrc::value::KStr, bits: u32) -> Res<Option<i64>> {
    let u = k.units();
    if u.is_empty() {
        return Ok(None);
    }
    if u.iter().any(|&c| c > 127 && crate::java::is_digit(char::from_u32(c as u32).unwrap_or('\0'))) {
        return Err(unsup(h, "toIntOrNull: a non-ASCII digit"));
    }
    let (neg, start) = match u[0] {
        0x2D => (true, 1),
        0x2B => (false, 1),
        _ => (false, 0),
    };
    if start == u.len() {
        return Ok(None);
    }
    let mut acc: i128 = 0;
    for &c in &u[start..] {
        if !(0x30..=0x39).contains(&c) {
            return Ok(None);
        }
        acc = acc * 10 + (c - 0x30) as i128;
        if acc > (1i128 << 64) {
            return Ok(None);
        }
    }
    let v = if neg { -acc } else { acc };
    let (lo, hi) = if bits == 32 { (i32::MIN as i128, i32::MAX as i128) } else { (i64::MIN as i128, i64::MAX as i128) };
    Ok(if v < lo || v > hi { None } else { Some(v as i64) })
}

fn to_int_or_null(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let k = kstr(h, this(h, &a, "toIntOrNull")?, "toIntOrNull")?;
    Ok(parse_whole(h, &k, 32)?.map(|v| Value::Int(v as i32)).unwrap_or(Value::Null))
}

fn to_long_or_null(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let k = kstr(h, this(h, &a, "toLongOrNull")?, "toLongOrNull")?;
    Ok(parse_whole(h, &k, 64)?.map(Value::Long).unwrap_or(Value::Null))
}

fn string_to_int(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let k = kstr(h, this(h, &a, "toInt")?, "toInt")?;
    match parse_whole(h, &k, 32)? {
        Some(v) => Ok(Value::Int(v as i32)),
        None => Err(exc(h, "NumberFormatException", format!("For input string: \"{}\"", k.to_string_lossy()))),
    }
}

fn string_to_long(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let k = kstr(h, this(h, &a, "toLong")?, "toLong")?;
    match parse_whole(h, &k, 64)? {
        Some(v) => Ok(Value::Long(v)),
        None => Err(exc(h, "NumberFormatException", format!("For input string: \"{}\"", k.to_string_lossy()))),
    }
}

// --- minOf / maxOf (kotlin.comparisons) --------------------------------------------------------

fn min_of2(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let mut best = need(h, &a, 0, "minOf")?.clone();
    for i in 1..3 {
        if let Some(x) = a.get(i) {
            let x = x.clone();
            if num_cmp(h, &x, &best)? == Ordering::Less {
                best = x;
            }
        }
    }
    Ok(best)
}

fn max_of2(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let mut best = need(h, &a, 0, "maxOf")?.clone();
    for i in 1..3 {
        if let Some(x) = a.get(i) {
            let x = x.clone();
            if num_cmp(h, &x, &best)? == Ordering::Greater {
                best = x;
            }
        }
    }
    Ok(best)
}

fn abs(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let (v, is_int) = whole(h, need(h, &a, 0, "abs")?, "abs")?;
    Ok(of_kind(v.wrapping_abs(), is_int))
}

pub fn register(t: &mut Table) {
    let nums = &[B::Int, B::Long, B::Double];
    ext(&[B::Number], "toInt", 0, 0, to_int).d("Long wraps, Double saturates (NaN is 0)").add(t);
    ext(&[B::Char], "toInt", 0, 0, to_int).d("deprecated spelling of code").pending().add(t);
    ext(&[B::Number], "toLong", 0, 0, to_long).add(t);
    ext(&[B::Number], "toDouble", 0, 0, to_double).add(t);
    ext(&[B::Int], "toChar", 0, 0, to_char).d("the low 16 bits").add(t);
    ext(nums, "coerceAtLeast", 1, 1, coerce_at_least).add(t);
    ext(nums, "coerceAtMost", 1, 1, coerce_at_most).add(t);
    ext(nums, "coerceIn", 2, 2, coerce_in).d("IllegalArgumentException when min > max").add(t);
    mem(&[B::Int, B::Long, B::Double, B::Char, B::String, B::Boolean], "compareTo", 1, 1, compare_to).d("String: the difference of the units, as Java; Char, Int, Long, Double, Boolean: -1, 0 or 1").add(t);
    ext(&[B::Int], "until", 1, 1, until).add(t);
    mem(&[B::Int], "rangeTo", 1, 1, range_to).add(t);
    ext(&[B::Int], "downTo", 1, 1, down_to).add(t);
    ext(&[B::IntRange], "step", 1, 1, step).add(t);
    ext(&[B::IntRange], "reversed", 0, 0, range_reversed).add(t);
    prop(&[B::IntRange], "first", range_first).add(t);
    prop(&[B::IntRange], "last", range_last).add(t);
    prop(&[B::IntRange], "step", range_step).add(t);
    mem(&[B::IntRange], "contains", 1, 1, range_contains).add(t);
    mem(&[B::IntRange], "isEmpty", 0, 0, range_is_empty).add(t);
    ext(&[B::String], "toIntOrNull", 0, 0, to_int_or_null).d("radix 10; a non-ASCII digit stops").add(t);
    ext(&[B::String], "toLongOrNull", 0, 0, to_long_or_null).add(t);
    ext(&[B::String], "toInt", 0, 0, string_to_int).d("NumberFormatException").add(t);
    ext(&[B::String], "toLong", 0, 0, string_to_long).add(t);
    top(COMPARISONS, "minOf", 2, 3, min_of2).add(t);
    top(COMPARISONS, "maxOf", 2, 3, max_of2).add(t);
    top("kotlin.math", "abs", 1, 1, abs).import("kotlin.math").add(t);
    let _ = (ok, KOTLIN);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn doubles_print_as_java_prints_them() {
        assert_eq!(double_to_string(1.0), "1.0");
        assert_eq!(double_to_string(0.5), "0.5");
        assert_eq!(double_to_string(123456.789), "123456.789");
        assert_eq!(double_to_string(1e7), "1.0E7");
        assert_eq!(double_to_string(12345678.0), "1.2345678E7");
        assert_eq!(double_to_string(0.001), "0.001");
        assert_eq!(double_to_string(0.0001), "1.0E-4");
        assert_eq!(double_to_string(-2.5), "-2.5");
        assert_eq!(double_to_string(100.0), "100.0");
        assert_eq!(double_to_string(f64::NAN), "NaN");
    }

    #[test]
    fn progressions_end_where_kotlin_ends_them() {
        assert_eq!(progression_last(1, 10, 3), 10);
        assert_eq!(progression_last(1, 9, 3), 7);
        assert_eq!(progression_last(10, 1, -4), 2);
        assert_eq!(progression_last(5, 1, 2), 1);
    }
}
