//! `Char` members. A Kotlin `Char` is a UTF-16 unit (`Value::Char(u16)`); the classifications are
//! `java.lang.Character`'s, from `src/java.rs`. A lone surrogate unit is in no letter / digit /
//! case class and is not white space, as in Java.

use super::util::*;
use super::{eprop, ext, mem, prop, COLLECTIONS};
use crate::java;
use crate::rulesrc::allow::{Args, BuiltinClass as B, Host, Table};
use crate::rulesrc::value::{Res, Value};

/// The `char` of a unit, `None` for a surrogate.
pub fn unit_char(u: u16) -> Option<char> {
    char::from_u32(u as u32)
}

pub fn is_letter(u: u16) -> bool {
    unit_char(u).is_some_and(java::is_letter)
}

pub fn is_digit(u: u16) -> bool {
    unit_char(u).is_some_and(java::is_digit)
}

pub fn is_whitespace(u: u16) -> bool {
    unit_char(u).is_some_and(java::kotlin_is_whitespace)
}

/// `Character.toUpperCase(char)`: the simple (one-to-one) mapping.
pub fn upper_unit(u: u16) -> u16 {
    let Some(c) = unit_char(u) else { return u };
    let mut it = c.to_uppercase();
    match (it.next(), it.next()) {
        (Some(x), None) if (x as u32) < 0x10000 => x as u16,
        _ => u,
    }
}

/// `Character.toLowerCase(char)`.
pub fn lower_unit(u: u16) -> u16 {
    if u == 0x130 {
        return 0x69;
    }
    let Some(c) = unit_char(u) else { return u };
    let mut it = c.to_lowercase();
    match (it.next(), it.next()) {
        (Some(x), None) if (x as u32) < 0x10000 => x as u16,
        _ => u,
    }
}

/// Kotlin's `Char.equals(other, ignoreCase = true)`.
pub fn char_eq_ic(a: u16, b: u16) -> bool {
    if a == b {
        return true;
    }
    let (ua, ub) = (upper_unit(a), upper_unit(b));
    ua == ub || lower_unit(ua) == lower_unit(ub)
}

fn the_char(h: &mut dyn Host, a: &Args<'_>, what: &str) -> Res<u16> {
    chr(h, this(h, a, what)?, what)
}

fn is_letter_f(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    Ok(Value::Bool(is_letter(the_char(h, &a, "isLetter")?)))
}

fn is_digit_f(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    Ok(Value::Bool(is_digit(the_char(h, &a, "isDigit")?)))
}

fn is_letter_or_digit(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let u = the_char(h, &a, "isLetterOrDigit")?;
    Ok(Value::Bool(unit_char(u).is_some_and(java::is_letter_or_digit)))
}

fn is_upper(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let u = the_char(h, &a, "isUpperCase")?;
    Ok(Value::Bool(unit_char(u).is_some_and(java::is_upper_case)))
}

fn is_lower(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let u = the_char(h, &a, "isLowerCase")?;
    Ok(Value::Bool(unit_char(u).is_some_and(java::is_lower_case)))
}

fn is_ws(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    Ok(Value::Bool(is_whitespace(the_char(h, &a, "isWhitespace")?)))
}

fn uppercase_char(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    Ok(Value::Char(upper_unit(the_char(h, &a, "uppercaseChar")?)))
}

fn lowercase_char(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    Ok(Value::Char(lower_unit(the_char(h, &a, "lowercaseChar")?)))
}

/// `Char.uppercase()` / `lowercase()`: `toString().uppercase()` (full mapping).
fn uppercase(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let u = the_char(h, &a, "uppercase")?;
    Ok(Value::Str(super::strings::upper_kstr(&unit_str(u))))
}

fn lowercase(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let u = the_char(h, &a, "lowercase")?;
    Ok(Value::Str(super::strings::lower_kstr(&unit_str(u))))
}

fn code(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    Ok(Value::Int(the_char(h, &a, "code")? as i32))
}

fn digit_value(h: &dyn Host, u: u16) -> Res<Option<i32>> {
    if (0x30..=0x39).contains(&u) {
        return Ok(Some((u - 0x30) as i32));
    }
    if is_digit(u) {
        return Err(unsup(h, "digitToInt: a non-ASCII digit"));
    }
    Ok(None)
}

fn digit_to_int(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let u = the_char(h, &a, "digitToInt")?;
    match digit_value(h, u)? {
        Some(d) => Ok(Value::Int(d)),
        None => Err(exc(h, "IllegalArgumentException", format!("Char {} is not a decimal digit", String::from_utf16_lossy(&[u])))),
    }
}

fn digit_to_int_or_null(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let u = the_char(h, &a, "digitToIntOrNull")?;
    Ok(digit_value(h, u)?.map(Value::Int).unwrap_or(Value::Null))
}

fn char_plus(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let u = the_char(h, &a, "plus")?;
    let n = int(h, need(h, &a, 0, "plus")?, "plus")?;
    Ok(Value::Char((u as i32).wrapping_add(n) as u16))
}

fn char_minus(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let u = the_char(h, &a, "minus")?;
    match need(h, &a, 0, "minus")? {
        Value::Int(n) => Ok(Value::Char((u as i32).wrapping_sub(*n) as u16)),
        Value::Char(c) => Ok(Value::Int(u as i32 - *c as i32)),
        _ => Err(unsup(h, "Char.minus: expected an Int or a Char")),
    }
}

fn is_surrogate(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let u = the_char(h, &a, "isSurrogate")?;
    Ok(Value::Bool((0xD800..=0xDFFF).contains(&u)))
}

pub fn register(t: &mut Table) {
    let c = &[B::Char];
    ext(c, "isLetter", 0, 0, is_letter_f).add(t);
    ext(c, "isDigit", 0, 0, is_digit_f).d("a non-ASCII decimal digit is `Character.isDigit` too").add(t);
    ext(c, "isLetterOrDigit", 0, 0, is_letter_or_digit).add(t);
    ext(c, "isUpperCase", 0, 0, is_upper).add(t);
    ext(c, "isLowerCase", 0, 0, is_lower).add(t);
    ext(c, "isWhitespace", 0, 0, is_ws).d("`Character.isWhitespace || isSpaceChar`").add(t);
    ext(c, "uppercaseChar", 0, 0, uppercase_char).d("`Character.toUpperCase(char)`, locale free").add(t);
    ext(c, "lowercaseChar", 0, 0, lowercase_char).add(t);
    ext(c, "uppercase", 0, 0, uppercase).d("a String: 'ß'.uppercase() is \"SS\"").add(t);
    ext(c, "lowercase", 0, 0, lowercase).add(t);
    eprop(c, "code", code).add(t);
    ext(c, "digitToInt", 0, 0, digit_to_int).d("IllegalArgumentException when not a digit").add(t);
    ext(c, "digitToIntOrNull", 0, 0, digit_to_int_or_null).add(t);
    ext(c, "isSurrogate", 0, 0, is_surrogate).add(t);
    mem(c, "plus", 1, 1, char_plus).add(t);
    mem(c, "minus", 1, 1, char_minus).add(t);
    let _ = (prop, COLLECTIONS);
}
