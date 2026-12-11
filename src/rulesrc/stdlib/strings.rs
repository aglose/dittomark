//! `String` / `CharSequence` members, over UTF-16 units. Kotlin's own algorithms are followed where
//! they differ from Java's or Rust's (`split` keeps trailing empty strings, `lines` splits on
//! `\r\n`, `\n` and `\r`, `trim` uses `Char.isWhitespace`, `lowercase` is `Locale.ROOT`).

use super::regex::{as_regex, regex_matches, regex_replace_all, regex_replace_first, regex_split};
use super::util::*;
use super::{ext, mem, prop, eprop, top, COLLECTIONS, KOTLIN, TEXT};
use crate::rulesrc::allow::{Args, BuiltinClass as B, Host, Table};
use crate::rulesrc::value::{KStr, Res, SeqSource, SeqVal, Value};
use std::rc::Rc;

use super::chars::{char_eq_ic, is_whitespace, lower_unit, upper_unit};

pub fn units(k: &KStr) -> Vec<u16> {
    k.units().into_owned()
}

pub fn from_units(u: &[u16]) -> Value {
    Value::Str(KStr::from_units(u))
}

fn bool_v(b: bool) -> Res<Value> {
    Ok(Value::Bool(b))
}

fn recv_str(h: &mut dyn Host, a: &Args<'_>, what: &str) -> Res<KStr> {
    kstr(h, this(h, a, what)?, what)
}

/// `String.lowercase()`: `toLowerCase(Locale.ROOT)`.
pub fn lower_kstr(k: &KStr) -> KStr {
    match k.as_str() {
        Some(s) => KStr::new(&s.to_lowercase()),
        None => KStr::from_units(&k.units().iter().map(|&u| lower_unit(u)).collect::<Vec<_>>()),
    }
}

/// `String.uppercase()`: `toUpperCase(Locale.ROOT)`.
pub fn upper_kstr(k: &KStr) -> KStr {
    match k.as_str() {
        Some(s) => KStr::new(&s.to_uppercase()),
        None => KStr::from_units(&k.units().iter().map(|&u| upper_unit(u)).collect::<Vec<_>>()),
    }
}

trait IntoValue {
    fn into_value(self) -> Value;
}

impl IntoValue for KStr {
    fn into_value(self) -> Value {
        Value::Str(self)
    }
}

// --- searching -----------------------------------------------------------------------------------

fn unit_eq(a: u16, b: u16, ic: bool) -> bool {
    a == b || (ic && char_eq_ic(a, b))
}

/// `regionMatches`: `len` units of `a` from `ai` against `b` from `bi`.
pub fn region_matches(a: &[u16], ai: i64, b: &[u16], bi: i64, len: usize, ic: bool) -> bool {
    if bi < 0 || ai < 0 || ai as usize + len > a.len() || bi as usize + len > b.len() {
        return false;
    }
    (0..len).all(|k| unit_eq(a[ai as usize + k], b[bi as usize + k], ic))
}

/// `indexOf(needle, from, ignoreCase)` as Kotlin gives it (`-1` for none).
pub fn index_of(hay: &[u16], needle: &[u16], from: i32, ic: bool) -> i32 {
    let n = hay.len() as i64;
    let m = needle.len() as i64;
    if !ic {
        // java.lang.String.indexOf(String, int)
        let from = (from as i64).max(0);
        if from >= n {
            return if m == 0 { n as i32 } else { -1 };
        }
        let mut i = from;
        while i + m <= n {
            if hay[i as usize..(i + m) as usize] == *needle {
                return i as i32;
            }
            i += 1;
        }
        return -1;
    }
    let mut i = (from as i64).max(0);
    while i <= n {
        if region_matches(hay, i, needle, 0, needle.len(), true) {
            return i as i32;
        }
        i += 1;
    }
    -1
}

/// `lastIndexOf(needle, from, ignoreCase)`.
pub fn last_index_of(hay: &[u16], needle: &[u16], from: i32, ic: bool) -> i32 {
    let n = hay.len() as i64;
    let m = needle.len() as i64;
    let mut i = (from as i64).min(n - m);
    if !ic && from < 0 {
        return -1;
    }
    while i >= 0 {
        if region_matches(hay, i, needle, 0, needle.len(), ic) {
            return i as i32;
        }
        i -= 1;
    }
    -1
}

fn index_of_unit(hay: &[u16], c: u16, from: i32, ic: bool) -> i32 {
    let mut i = (from as i64).max(0);
    while (i as usize) < hay.len() {
        if unit_eq(hay[i as usize], c, ic) {
            return i as i32;
        }
        i += 1;
    }
    -1
}

fn last_index_of_unit(hay: &[u16], c: u16, from: i32, ic: bool) -> i32 {
    let mut i = (from as i64).min(hay.len() as i64 - 1);
    while i >= 0 {
        if unit_eq(hay[i as usize], c, ic) {
            return i as i32;
        }
        i -= 1;
    }
    -1
}

/// A delimiter / needle argument: a `String` or a `Char`, as units.
fn needle(h: &dyn Host, v: &Value, what: &str) -> Res<Vec<u16>> {
    match v {
        Value::Char(c) => Ok(vec![*c]),
        _ => Ok(units(&kstr(h, v, what)?)),
    }
}

fn index_of_f(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = units(&recv_str(h, &a, "indexOf")?);
    let from = opt_int(h, &a, 1, 0, "indexOf")?;
    let ic = flag(h, &a, 2, false, "indexOf")?;
    let n = need(h, &a, 0, "indexOf")?;
    Ok(Value::Int(match n {
        Value::Char(c) => index_of_unit(&r, *c, from, ic),
        v => index_of(&r, &needle(h, v, "indexOf")?, from, ic),
    }))
}

fn last_index_of_f(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = units(&recv_str(h, &a, "lastIndexOf")?);
    let from = opt_int(h, &a, 1, r.len() as i32 - 1, "lastIndexOf")?;
    let ic = flag(h, &a, 2, false, "lastIndexOf")?;
    let n = need(h, &a, 0, "lastIndexOf")?;
    Ok(Value::Int(match n {
        Value::Char(c) => last_index_of_unit(&r, *c, from, ic),
        v => last_index_of(&r, &needle(h, v, "lastIndexOf")?, from, ic),
    }))
}

/// Both strings when they are valid UTF-8, where a UTF-8 prefix (suffix) is exactly a UTF-16
/// one: the case-sensitive `startsWith` / `endsWith` of one string argument then needs no copy.
fn plain_pair<'v>(a: &'v Args<'_>) -> Option<(&'v str, &'v str)> {
    match (&a.recv, a.args.first()) {
        (Some(Value::Str(r)), Some(Some(Value::Str(p)))) if a.args[1..].iter().all(Option::is_none) => Some((r.as_str()?, p.as_str()?)),
        _ => None,
    }
}

fn starts_with(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    if let Some((r, p)) = plain_pair(&a) {
        return bool_v(r.starts_with(p));
    }
    let r = units(&recv_str(h, &a, "startsWith")?);
    let p = need(h, &a, 0, "startsWith")?.clone();
    // startsWith(prefix, ignoreCase) or startsWith(prefix, startIndex, ignoreCase)
    let (start, ic) = match (a.get(1), a.get(2)) {
        (Some(Value::Int(i)), None) => (*i, false),
        (Some(Value::Int(i)), Some(b)) => (*i, boolean(h, b, "startsWith")?),
        (Some(b), None) => (0, boolean(h, b, "startsWith")?),
        (None, Some(b)) => (0, boolean(h, b, "startsWith")?),
        _ => (0, false),
    };
    if let Value::Char(c) = p {
        return bool_v(start == 0 && !r.is_empty() && unit_eq(r[0], c, ic));
    }
    let p = needle(h, &p, "startsWith")?;
    bool_v(region_matches(&r, start as i64, &p, 0, p.len(), ic))
}

fn ends_with(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    if let Some((r, p)) = plain_pair(&a) {
        return bool_v(r.ends_with(p));
    }
    let r = units(&recv_str(h, &a, "endsWith")?);
    let p = need(h, &a, 0, "endsWith")?.clone();
    let ic = flag(h, &a, 1, false, "endsWith")?;
    if let Value::Char(c) = p {
        return bool_v(!r.is_empty() && unit_eq(r[r.len() - 1], c, ic));
    }
    let p = needle(h, &p, "endsWith")?;
    if p.len() > r.len() {
        return bool_v(false);
    }
    bool_v(region_matches(&r, (r.len() - p.len()) as i64, &p, 0, p.len(), ic))
}

fn contains(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let rk = recv_str(h, &a, "contains")?;
    let ic = flag(h, &a, 1, false, "contains")?;
    let n = need(h, &a, 0, "contains")?.clone();
    if let Some(re) = as_regex(&n) {
        return bool_v(super::regex::contains_match_in(h, &re, &rk)?);
    }
    if !ic {
        if let (Some(x), Some(y)) = (rk.as_str(), n_as_str(&n)) {
            return bool_v(x.contains(y.as_str()));
        }
    }
    let r = units(&rk);
    bool_v(match &n {
        Value::Char(c) => index_of_unit(&r, *c, 0, ic) >= 0,
        v => index_of(&r, &needle(h, v, "contains")?, 0, ic) >= 0,
    })
}

fn n_as_str(v: &Value) -> Option<String> {
    match v {
        Value::Str(k) => k.as_str().map(|s| s.to_string()),
        Value::Char(c) => char::from_u32(*c as u32).map(|c| c.to_string()),
        _ => None,
    }
}

// --- slicing ---------------------------------------------------------------------------------

fn sioobe(h: &dyn Host, begin: i32, end: i32, len: u32) -> crate::rulesrc::value::Unwind {
    exc(h, "StringIndexOutOfBoundsException", format!("begin {begin}, end {end}, length {len}"))
}

fn substring(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let k = recv_str(h, &a, "substring")?;
    let start = int(h, need(h, &a, 0, "substring")?, "substring")?;
    let end = opt_int(h, &a, 1, k.len() as i32, "substring")?;
    if start < 0 || end < 0 {
        return Err(sioobe(h, start, end, k.len()));
    }
    match k.substring(start as u32, end as u32) {
        Some(s) => Ok(Value::Str(s)),
        None => Err(sioobe(h, start, end, k.len())),
    }
}

fn sub_units(k: &KStr, start: usize, end: usize) -> Value {
    Value::Str(k.substring(start as u32, end as u32).unwrap_or_else(|| KStr::new("")))
}

/// `substringBefore` / `After` and their `Last` forms.
fn substring_around(h: &mut dyn Host, a: &Args<'_>, what: &str, before: bool, last: bool) -> Res<Value> {
    let k = recv_str(h, a, what)?;
    let r = units(&k);
    let d = needle(h, need(h, a, 0, what)?, what)?;
    let idx = if last { last_index_of(&r, &d, r.len() as i32 - 1, false) } else { index_of(&r, &d, 0, false) };
    // lastIndexOf(char) and lastIndexOf(string) agree on a non-empty delimiter; for the empty
    // string Kotlin's lastIndexOf starts at lastIndex.
    if idx < 0 {
        return Ok(match a.get(1) {
            Some(v) => v.clone(),
            None => Value::Str(k),
        });
    }
    let idx = idx as usize;
    Ok(if before { sub_units(&k, 0, idx) } else { sub_units(&k, idx + d.len(), r.len()) })
}

fn substring_before(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    substring_around(h, &a, "substringBefore", true, false)
}

fn substring_after(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    substring_around(h, &a, "substringAfter", false, false)
}

fn substring_before_last(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    substring_around(h, &a, "substringBeforeLast", true, true)
}

fn substring_after_last(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    substring_around(h, &a, "substringAfterLast", false, true)
}

fn remove_prefix(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let k = recv_str(h, &a, "removePrefix")?;
    let p = kstr(h, need(h, &a, 0, "removePrefix")?, "removePrefix")?;
    let (r, pu) = (units(&k), units(&p));
    if region_matches(&r, 0, &pu, 0, pu.len(), false) {
        return Ok(sub_units(&k, pu.len(), r.len()));
    }
    Ok(Value::Str(k))
}

fn remove_suffix(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let k = recv_str(h, &a, "removeSuffix")?;
    let p = kstr(h, need(h, &a, 0, "removeSuffix")?, "removeSuffix")?;
    let (r, pu) = (units(&k), units(&p));
    if pu.len() <= r.len() && region_matches(&r, (r.len() - pu.len()) as i64, &pu, 0, pu.len(), false) {
        return Ok(sub_units(&k, 0, r.len() - pu.len()));
    }
    Ok(Value::Str(k))
}

fn remove_surrounding(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let k = recv_str(h, &a, "removeSurrounding")?;
    let p = kstr(h, need(h, &a, 0, "removeSurrounding")?, "removeSurrounding")?;
    let sfx = match a.get(1) {
        Some(v) => kstr(h, v, "removeSurrounding")?,
        None => p.clone(),
    };
    let (r, pu, su) = (units(&k), units(&p), units(&sfx));
    if r.len() >= pu.len() + su.len() && region_matches(&r, 0, &pu, 0, pu.len(), false) && region_matches(&r, (r.len() - su.len()) as i64, &su, 0, su.len(), false) {
        return Ok(sub_units(&k, pu.len(), r.len() - su.len()));
    }
    Ok(Value::Str(k))
}

// --- trimming and case -----------------------------------------------------------------------

/// What `trim` removes: white space, a set of chars, or what a predicate accepts.
fn trim_by(h: &mut dyn Host, a: &Args<'_>, what: &str, start: bool, end: bool) -> Res<Value> {
    let k = recv_str(h, a, what)?;
    let r = units(&k);
    let mut chars: Vec<u16> = Vec::new();
    let mut pred: Option<Value> = None;
    for i in 0..a.args.len() {
        match a.get(i) {
            Some(Value::Char(c)) => chars.push(*c),
            Some(f @ Value::Fun(_)) => pred = Some(f.clone()),
            Some(_) => return Err(unsup(h, format!("{what}: unexpected argument"))),
            None => {}
        }
    }
    let is_trim = |h: &mut dyn Host, u: u16| -> Res<bool> {
        if let Some(f) = &pred {
            return truthy(h, f, Value::Char(u));
        }
        if !chars.is_empty() {
            return Ok(chars.contains(&u));
        }
        Ok(is_whitespace(u))
    };
    let (mut lo, mut hi) = (0usize, r.len());
    if start {
        while lo < hi && is_trim(h, r[lo])? {
            lo += 1;
        }
    }
    if end {
        while hi > lo && is_trim(h, r[hi - 1])? {
            hi -= 1;
        }
    }
    Ok(sub_units(&k, lo, hi))
}

fn trim(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    trim_by(h, &a, "trim", true, true)
}

fn trim_start(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    trim_by(h, &a, "trimStart", true, false)
}

fn trim_end(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    trim_by(h, &a, "trimEnd", false, true)
}

fn lowercase(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    Ok(Value::Str(lower_kstr(&recv_str(h, &a, "lowercase")?)))
}

fn uppercase(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    Ok(Value::Str(upper_kstr(&recv_str(h, &a, "uppercase")?)))
}

fn reversed(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = units(&recv_str(h, &a, "reversed")?);
    let mut out = Vec::with_capacity(r.len());
    let mut i = r.len();
    while i > 0 {
        let u = r[i - 1];
        if (0xDC00..0xE000).contains(&u) && i >= 2 && (0xD800..0xDC00).contains(&r[i - 2]) {
            out.push(r[i - 2]);
            out.push(u);
            i -= 2;
        } else {
            out.push(u);
            i -= 1;
        }
    }
    // Java's StringBuilder.reverse keeps a valid pair in order: high first.
    Ok(from_units(&out))
}

fn pad(h: &mut dyn Host, a: &Args<'_>, what: &str, front: bool) -> Res<Value> {
    let k = recv_str(h, a, what)?;
    let n = int(h, need(h, a, 0, what)?, what)?;
    let c = match a.get(1) {
        Some(v) => chr(h, v, what)?,
        None => 0x20,
    };
    if n < 0 {
        return Err(exc(h, "IllegalArgumentException", format!("Desired length {n} is less than zero.")));
    }
    if n as u32 <= k.len() {
        return Ok(Value::Str(k));
    }
    if n as u32 > h.budgets().size {
        return Err(size_stop(h));
    }
    let padding = vec![c; n as usize - k.len() as usize];
    let mut out = units(&k);
    if front {
        let mut p = padding;
        p.extend(out);
        out = p;
    } else {
        out.extend(padding);
    }
    Ok(from_units(&out))
}

fn pad_start(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    pad(h, &a, "padStart", true)
}

fn pad_end(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    pad(h, &a, "padEnd", false)
}

fn repeat(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let k = recv_str(h, &a, "repeat")?;
    let n = int(h, need(h, &a, 0, "repeat")?, "repeat")?;
    if n < 0 {
        return Err(exc(h, "IllegalArgumentException", format!("Count 'n' must be non-negative, but was {n}.")));
    }
    if (n as u64) * k.len() as u64 > h.budgets().size as u64 {
        return Err(size_stop(h));
    }
    let u = units(&k);
    let mut out = Vec::with_capacity(u.len() * n as usize);
    for _ in 0..n {
        out.extend_from_slice(&u);
    }
    Ok(from_units(&out))
}

// --- replace ---------------------------------------------------------------------------------

/// `String.replace(old, new, ignoreCase)` for non-empty-or-empty `old`.
pub fn replace_all(hay: &[u16], old: &[u16], new: &[u16], ic: bool) -> Vec<u16> {
    let mut occ = index_of(hay, old, 0, ic);
    if occ < 0 {
        return hay.to_vec();
    }
    let step = old.len().max(1) as i32;
    let mut out = Vec::new();
    let mut i = 0usize;
    loop {
        out.extend_from_slice(&hay[i..occ as usize]);
        out.extend_from_slice(new);
        i = occ as usize + old.len();
        if occ as usize >= hay.len() {
            break;
        }
        occ = index_of(hay, old, occ + step, ic);
        if occ <= 0 {
            break;
        }
    }
    out.extend_from_slice(&hay[i.min(hay.len())..]);
    out
}

fn replace(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let k = recv_str(h, &a, "replace")?;
    let old = need(h, &a, 0, "replace")?.clone();
    if let Some(re) = as_regex(&old) {
        // the replacement, or the transform lambda (a trailing lambda lands in the last slot)
        let rep = a.args.iter().skip(1).flatten().next().cloned().ok_or_else(|| unsup(h, "replace: missing the replacement"))?;
        return regex_replace_all(h, &re, &k, &rep);
    }
    let new = need(h, &a, 1, "replace")?.clone();
    let ic = flag(h, &a, 2, false, "replace")?;
    let (o, n) = (needle(h, &old, "replace")?, needle(h, &new, "replace")?);
    Ok(from_units(&replace_all(&units(&k), &o, &n, ic)))
}

fn replace_first(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let k = recv_str(h, &a, "replaceFirst")?;
    let old = need(h, &a, 0, "replaceFirst")?.clone();
    if let Some(re) = as_regex(&old) {
        let rep = need(h, &a, 1, "replaceFirst")?.clone();
        return regex_replace_first(h, &re, &k, &rep);
    }
    let new = need(h, &a, 1, "replaceFirst")?.clone();
    let ic = flag(h, &a, 2, false, "replaceFirst")?;
    let (o, n) = (needle(h, &old, "replaceFirst")?, needle(h, &new, "replaceFirst")?);
    let r = units(&k);
    let i = index_of(&r, &o, 0, ic);
    if i < 0 {
        return Ok(Value::Str(k));
    }
    let i = i as usize;
    let mut out = r[..i].to_vec();
    out.extend_from_slice(&n);
    out.extend_from_slice(&r[i + o.len()..]);
    Ok(from_units(&out))
}

fn replace_first_char(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let k = recv_str(h, &a, "replaceFirstChar")?;
    let f = need(h, &a, 0, "replaceFirstChar")?.clone();
    let r = units(&k);
    if r.is_empty() {
        return Ok(Value::Str(k));
    }
    let res = h.invoke(&f, &[Value::Char(r[0])])?;
    let mut out = match &res {
        Value::Char(c) => vec![*c],
        Value::Str(s) => units(s),
        _ => return Err(unsup(h, "replaceFirstChar: the lambda must return a Char or a String")),
    };
    out.extend_from_slice(&r[1..]);
    Ok(from_units(&out))
}

// --- splitting -------------------------------------------------------------------------------

fn string_list(parts: Vec<Vec<u16>>) -> Value {
    Value::list(parts.iter().map(|p| from_units(p)).collect())
}

fn split(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let k = recv_str(h, &a, "split")?;
    let first = need(h, &a, 0, "split")?.clone();
    if let Some(re) = as_regex(&first) {
        let limit = opt_int(h, &a, 1, 0, "split")?;
        return regex_split(h, &re, &k, limit);
    }
    // delimiters, then ignoreCase, then limit (named arguments leave a gap)
    let mut delims: Vec<Vec<u16>> = Vec::new();
    let mut i = 0;
    while let Some(v) = a.get(i) {
        if matches!(v, Value::Str(_) | Value::Char(_)) {
            delims.push(needle(h, v, "split")?);
            i += 1;
        } else {
            break;
        }
    }
    if delims.len() != 1 || delims[0].is_empty() {
        return Err(unsup(h, "split: only a single, non-empty delimiter is modelled"));
    }
    let mut rest = a.args.get(i..).unwrap_or(&[]).iter();
    let mut ic = false;
    let mut limit = 0;
    if let Some(slot) = rest.next() {
        match slot {
            Some(Value::Bool(b)) => ic = *b,
            Some(Value::Int(n)) => limit = *n,
            _ => {}
        }
    }
    if let Some(Some(Value::Int(n))) = rest.next() {
        limit = *n;
    }
    if limit < 0 {
        return Err(exc(h, "IllegalArgumentException", format!("Limit must be non-negative, but was {limit}")));
    }
    let r = units(&k);
    let d = &delims[0];
    let mut next = index_of(&r, d, 0, ic);
    if next < 0 || limit == 1 {
        return Ok(Value::list(vec![Value::Str(k)]));
    }
    let limited = limit > 0;
    let mut out: Vec<Vec<u16>> = Vec::new();
    let mut cur = 0usize;
    loop {
        out.push(r[cur..next as usize].to_vec());
        cur = next as usize + d.len();
        if limited && out.len() as i32 == limit - 1 {
            break;
        }
        next = index_of(&r, d, cur as i32, ic);
        if next < 0 {
            break;
        }
    }
    out.push(r[cur..].to_vec());
    Ok(string_list(out))
}

/// The lines of a string, as `lines()` splits them.
pub fn split_lines(r: &[u16]) -> Vec<Vec<u16>> {
    let mut out = Vec::new();
    let mut cur = Vec::new();
    let mut i = 0;
    while i < r.len() {
        match r[i] {
            0x0D if r.get(i + 1) == Some(&0x0A) => {
                out.push(std::mem::take(&mut cur));
                i += 2;
            }
            0x0A | 0x0D => {
                out.push(std::mem::take(&mut cur));
                i += 1;
            }
            c => {
                cur.push(c);
                i += 1;
            }
        }
    }
    out.push(cur);
    out
}

fn lines(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    Ok(string_list(split_lines(&units(&recv_str(h, &a, "lines")?))))
}

fn line_sequence(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let ls = split_lines(&units(&recv_str(h, &a, "lineSequence")?));
    Ok(Value::Seq(Rc::new(SeqVal { source: SeqSource::Values(ls.iter().map(|p| from_units(p)).collect()), ops: Vec::new() })))
}

fn indent_width(l: &[u16]) -> usize {
    l.iter().position(|&u| !is_whitespace(u)).unwrap_or(l.len())
}

fn is_blank_u(l: &[u16]) -> bool {
    l.iter().all(|&u| is_whitespace(u))
}

/// `reindent`: drop blank first / last lines, cut each line with `cut`, join with `\n`.
fn reindent(lines: Vec<Vec<u16>>, cut: &dyn Fn(&[u16]) -> Option<Vec<u16>>) -> Value {
    let last = lines.len() - 1;
    let mut out: Vec<u16> = Vec::new();
    let mut first = true;
    for (i, l) in lines.iter().enumerate() {
        if (i == 0 || i == last) && is_blank_u(l) {
            continue;
        }
        if !first {
            out.push(0x0A);
        }
        first = false;
        match cut(l) {
            Some(c) => out.extend(c),
            None => out.extend_from_slice(l),
        }
    }
    from_units(&out)
}

fn trim_indent(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let ls = split_lines(&units(&recv_str(h, &a, "trimIndent")?));
    let min = ls.iter().filter(|l| !is_blank_u(l)).map(|l| indent_width(l)).min().unwrap_or(0);
    Ok(reindent(ls, &|l: &[u16]| Some(l[min.min(l.len())..].to_vec())))
}

fn trim_margin(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let ls = split_lines(&units(&recv_str(h, &a, "trimMargin")?));
    let prefix = match a.get(0) {
        Some(v) => units(&kstr(h, v, "trimMargin")?),
        None => vec![0x7C],
    };
    if is_blank_u(&prefix) {
        return Err(exc(h, "IllegalArgumentException", "marginPrefix must be non-blank string."));
    }
    Ok(reindent(ls, &|l: &[u16]| {
        let i = l.iter().position(|&u| !is_whitespace(u))?;
        if region_matches(l, i as i64, &prefix, 0, prefix.len(), false) {
            Some(l[i + prefix.len()..].to_vec())
        } else {
            None
        }
    }))
}

// --- simple members ----------------------------------------------------------------------------

fn length(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    Ok(Value::Int(recv_str(h, &a, "length")?.len() as i32))
}

fn last_index(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    Ok(Value::Int(recv_str(h, &a, "lastIndex")?.len() as i32 - 1))
}

fn indices(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let n = recv_str(h, &a, "indices")?.len() as i32;
    Ok(Value::Range(crate::rulesrc::value::IntRange { first: 0, last: n - 1, step: 1 }))
}

fn get(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let k = recv_str(h, &a, "get")?;
    let i = int(h, need(h, &a, 0, "get")?, "get")?;
    if i >= 0 {
        if let Some(u) = k.unit_at(i as u32) {
            return Ok(Value::Char(u));
        }
    }
    Err(exc(h, "StringIndexOutOfBoundsException", format!("index {i}, length {}", k.len())))
}

/// `CharSequence.getOrNull(index)`: the UTF-16 unit, or null outside the indices.
fn get_or_null(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let k = recv_str(h, &a, "getOrNull")?;
    let i = int(h, need(h, &a, 0, "getOrNull")?, "getOrNull")?;
    Ok(if i >= 0 { k.unit_at(i as u32).map_or(Value::Null, Value::Char) } else { Value::Null })
}

fn is_empty(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    bool_v(recv_str(h, &a, "isEmpty")?.is_empty())
}

fn is_not_empty(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    bool_v(!recv_str(h, &a, "isNotEmpty")?.is_empty())
}

fn is_blank(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    bool_v(is_blank_u(&units(&recv_str(h, &a, "isBlank")?)))
}

fn is_not_blank(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    bool_v(!is_blank_u(&units(&recv_str(h, &a, "isNotBlank")?)))
}

fn is_null_or_empty(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    match a.recv.as_ref() {
        None | Some(Value::Null) => bool_v(true),
        Some(Value::List(l)) => bool_v(l.borrow().items.is_empty()),
        Some(Value::Set(l)) => bool_v(l.borrow().items.is_empty()),
        Some(Value::Map(l)) => bool_v(l.borrow().keys.is_empty()),
        Some(v) => bool_v(kstr(h, v, "isNullOrEmpty")?.is_empty()),
    }
}

fn is_null_or_blank(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    match a.recv.as_ref() {
        None | Some(Value::Null) => bool_v(true),
        Some(v) => bool_v(is_blank_u(&units(&kstr(h, v, "isNullOrBlank")?))),
    }
}

/// `x.orEmpty()`: the receiver, or the empty value of its static type, which a null does not
/// tell (`String?` or `List?`): then the rule stops.
fn or_empty(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    match a.recv.as_ref() {
        None | Some(Value::Null) => Err(unsup(h, "orEmpty on null: its static type (String, List, Set, Map) is not known at run time")),
        Some(v) => Ok(v.clone()),
    }
}

fn if_empty(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = this(h, &a, "ifEmpty")?.clone();
    let empty = match &r {
        Value::Str(k) => k.is_empty(),
        Value::List(l) => l.borrow().items.is_empty(),
        Value::Set(l) => l.borrow().items.is_empty(),
        Value::Map(l) => l.borrow().keys.is_empty(),
        _ => return Err(unsup(h, "ifEmpty: unexpected receiver")),
    };
    if empty {
        let f = need(h, &a, 0, "ifEmpty")?.clone();
        return h.invoke(&f, &[]);
    }
    Ok(r)
}

fn if_blank(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let k = recv_str(h, &a, "ifBlank")?;
    if is_blank_u(&units(&k)) {
        let f = need(h, &a, 0, "ifBlank")?.clone();
        return h.invoke(&f, &[]);
    }
    Ok(Value::Str(k))
}

fn plus(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let k = recv_str(h, &a, "plus")?;
    let o = a.arg(0);
    let o = h.to_kstring(&o)?;
    Ok(Value::Str(k.concat(&o)))
}

/// `Any.toString()`: `null` prints as "null".
fn to_string(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let v = a.this();
    Ok(Value::Str(h.to_kstring(&v)?))
}

/// `Any.equals(other)` and `String.equals(other, ignoreCase)`.
fn equals(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let x = a.this();
    let y = a.arg(0);
    let ic = flag(h, &a, 1, false, "equals")?;
    if ic {
        match (&x, &y) {
            (Value::Str(p), Value::Str(q)) => {
                let (p, q) = (units(p), units(q));
                return bool_v(p.len() == q.len() && region_matches(&p, 0, &q, 0, p.len(), true));
            }
            (Value::Char(p), Value::Char(q)) => return bool_v(char_eq_ic(*p, *q)),
            (Value::Null, Value::Null) => return bool_v(true),
            (Value::Null, _) | (_, Value::Null) => return bool_v(false),
            _ => return Err(unsup(h, "equals(ignoreCase): expected two strings")),
        }
    }
    bool_v(h.equals(&x, &y)?)
}

fn content_equals(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let x = recv_str(h, &a, "contentEquals")?;
    let y = kstr(h, need(h, &a, 0, "contentEquals")?, "contentEquals")?;
    let ic = flag(h, &a, 1, false, "contentEquals")?;
    let (p, q) = (units(&x), units(&y));
    bool_v(p.len() == q.len() && region_matches(&p, 0, &q, 0, p.len(), ic))
}

fn hash_code(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    Ok(Value::Int(crate::rulesrc::value::java_string_hash(&recv_str(h, &a, "hashCode")?)))
}

fn matches_f(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let k = recv_str(h, &a, "matches")?;
    let r = need(h, &a, 0, "matches")?.clone();
    if let Some(re) = as_regex(&r) {
        return bool_v(regex_matches(h, &re, &k)?);
    }
    Err(unsup(h, "matches: only the Regex overload (String.matches(String) is hidden in Kotlin)"))
}

fn to_regex(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let k = recv_str(h, &a, "toRegex")?;
    let opts: Vec<Value> = a.get(0).cloned().into_iter().collect();
    super::regex::new_regex(h, &k, &opts)
}

pub fn register(t: &mut Table) {
    let cs = &[B::String];
    let any_cs = &[B::CharSequence];
    prop(any_cs, "length", length).add(t);
    eprop(any_cs, "lastIndex", last_index).add(t);
    eprop(any_cs, "indices", indices).add(t);
    mem(any_cs, "get", 1, 1, get).d("StringIndexOutOfBoundsException").add(t);
    ext(any_cs, "getOrNull", 1, 1, get_or_null).d("UTF-16 units; null outside the indices").add(t);
    ext(any_cs, "isEmpty", 0, 0, is_empty).add(t);
    ext(any_cs, "isNotEmpty", 0, 0, is_not_empty).add(t);
    ext(any_cs, "isBlank", 0, 0, is_blank).d("every unit is Char.isWhitespace").add(t);
    ext(any_cs, "isNotBlank", 0, 0, is_not_blank).add(t);
    ext(&[B::Any], "isNullOrEmpty", 0, 0, is_null_or_empty).d("String?, Collection?, Map?").add(t);
    ext(&[B::Any], "isNullOrBlank", 0, 0, is_null_or_blank).add(t);
    ext(&[B::Any], "orEmpty", 0, 0, or_empty).d("a null receiver stops: its static type is unknown (the evaluator answers `psiElement.name.orEmpty()`)").add(t);
    ext(&[B::Any], "ifEmpty", 1, 1, if_empty).inl().add(t);
    ext(any_cs, "ifBlank", 1, 1, if_blank).inl().add(t);
    ext(any_cs, "startsWith", 1, 3, starts_with).p(&["prefix", "ignoreCase"]).d("String or Char; (prefix, ignoreCase) or (prefix, startIndex, ignoreCase)").add(t);
    ext(any_cs, "endsWith", 1, 2, ends_with).p(&["suffix", "ignoreCase"]).add(t);
    ext(any_cs, "contains", 1, 2, contains).p(&["other", "ignoreCase"]).d("String, Char or Regex").add(t);
    ext(any_cs, "indexOf", 1, 3, index_of_f).p(&["string", "startIndex", "ignoreCase"]).add(t);
    ext(any_cs, "lastIndexOf", 1, 3, last_index_of_f).p(&["string", "startIndex", "ignoreCase"]).add(t);
    mem(cs, "substring", 1, 2, substring).p(&["startIndex", "endIndex"]).d("StringIndexOutOfBoundsException").add(t);
    ext(any_cs, "substringBefore", 1, 2, substring_before).p(&["delimiter", "missingDelimiterValue"]).add(t);
    ext(any_cs, "substringAfter", 1, 2, substring_after).p(&["delimiter", "missingDelimiterValue"]).add(t);
    ext(any_cs, "substringBeforeLast", 1, 2, substring_before_last).p(&["delimiter", "missingDelimiterValue"]).add(t);
    ext(any_cs, "substringAfterLast", 1, 2, substring_after_last).p(&["delimiter", "missingDelimiterValue"]).add(t);
    ext(any_cs, "removePrefix", 1, 1, remove_prefix).add(t);
    ext(any_cs, "removeSuffix", 1, 1, remove_suffix).add(t);
    ext(any_cs, "removeSurrounding", 1, 2, remove_surrounding).add(t);
    ext(any_cs, "trim", 0, u8::MAX, trim).inl().d("white space, chars, or a predicate").add(t);
    ext(any_cs, "trimStart", 0, u8::MAX, trim_start).inl().add(t);
    ext(any_cs, "trimEnd", 0, u8::MAX, trim_end).inl().add(t);
    ext(cs, "lowercase", 0, 0, lowercase).d("Locale.ROOT").add(t);
    ext(cs, "uppercase", 0, 0, uppercase).d("Locale.ROOT").add(t);
    ext(any_cs, "reversed", 0, 0, reversed).add(t);
    ext(any_cs, "padStart", 1, 2, pad_start).p(&["length", "padChar"]).add(t);
    ext(any_cs, "padEnd", 1, 2, pad_end).p(&["length", "padChar"]).add(t);
    ext(any_cs, "repeat", 1, 1, repeat).add(t);
    ext(any_cs, "replace", 2, 3, replace).p(&["oldValue", "newValue", "ignoreCase"]).inl().d("String, Char or Regex (a `$` or `\\` replacement stops)").add(t);
    ext(any_cs, "replaceFirst", 2, 3, replace_first).p(&["oldValue", "newValue", "ignoreCase"]).add(t);
    ext(any_cs, "replaceFirstChar", 1, 1, replace_first_char).inl().add(t);
    ext(any_cs, "split", 1, 4, split).p(&["delimiters", "ignoreCase", "limit"]).d("one non-empty delimiter, or a Regex").add(t);
    ext(any_cs, "lines", 0, 0, lines).d("splits on \\r\\n, \\n and \\r; keeps a trailing empty line").add(t);
    ext(any_cs, "lineSequence", 0, 0, line_sequence).add(t);
    ext(cs, "trimIndent", 0, 0, trim_indent).add(t);
    ext(cs, "trimMargin", 0, 1, trim_margin).p(&["marginPrefix"]).add(t);
    ext(any_cs, "plus", 1, 1, plus).add(t);
    ext(&[B::Any], "toString", 0, 0, to_string).d("null prints as \"null\"").add(t);
    mem(&[B::Any], "equals", 1, 2, equals).p(&["other", "ignoreCase"]).d("ignoreCase for String and Char").add(t);
    ext(any_cs, "contentEquals", 1, 2, content_equals).p(&["other", "ignoreCase"]).add(t);
    mem(cs, "hashCode", 0, 0, hash_code).d("java.lang.String.hashCode").add(t);
    ext(any_cs, "matches", 1, 1, matches_f).d("`s matches Regex(...)`").add(t);
    ext(&[B::String], "toRegex", 0, 1, to_regex).add(t);
    let _ = (top, COLLECTIONS, KOTLIN, TEXT);
}
