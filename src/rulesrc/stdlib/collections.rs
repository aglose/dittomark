//! Iterable / Collection / List / Set members, and the same functions on `Sequence` (lazy: the
//! operations of `SeqOp`, the terminal ones pull element by element) and on `CharSequence`
//! (a string is an iterable of `Char`s; `filter`, `take`, `drop` give a string).
//!
//! Order is insertion order everywhere (`LinkedHashSet` / `LinkedHashMap`); `Iterable` functions
//! over a `HashSet` are refused where it is built (`hashSetOf`).

use super::util::*;
use super::{ext, mem, prop, eprop, indexed};
use crate::rulesrc::allow::{Args, BuiltinClass as B, Host, Table};
use crate::rulesrc::value::{IntRange, KStr, ListVal, Res, SeqOp, Value};
use std::cell::RefCell;
use std::cmp::Ordering;
use std::rc::Rc;

pub(crate) const ITER: &[B] = &[B::Iterable];
pub(crate) const SEQ: &[B] = &[B::Sequence];
pub(crate) const CS: &[B] = &[B::CharSequence];
pub(crate) const COLL: &[B] = &[B::Collection];

/// Owner sets for the functions shared by iterables, sequences and strings.
const ALL3: &[B] = &[B::Iterable, B::Sequence, B::CharSequence, B::Map];
const IS: &[B] = &[B::Iterable, B::Sequence];
const ISC: &[B] = &[B::Iterable, B::Sequence, B::CharSequence];

fn recv(h: &mut dyn Host, a: &Args<'_>, what: &str) -> Res<Value> {
    Ok(this(h, a, what)?.clone())
}

fn lam(h: &mut dyn Host, a: &Args<'_>, i: usize, what: &str) -> Res<Value> {
    match a.get(i) {
        Some(f @ Value::Fun(_)) => Ok(f.clone()),
        Some(Value::Null) => Err(npe(h, what)),
        _ => Err(unsup(h, format!("{what}: expected a lambda"))),
    }
}

fn b(x: bool) -> Res<Value> {
    Ok(Value::Bool(x))
}

fn nsee(h: &dyn Host, m: &str) -> crate::rulesrc::value::Unwind {
    exc(h, "NoSuchElementException", m.to_string())
}

fn empty_msg(r: &Value) -> &'static str {
    match r {
        Value::Seq(_) => "Sequence is empty.",
        Value::Str(_) => "Char sequence is empty.",
        _ => "List is empty.",
    }
}

/// The elements of a string / iterable as the result type of `filter`-like functions: a string
/// for a string receiver, else a list.
/// A list result, or a sequence over the computed items when the receiver was a sequence (an
/// eager stand-in for the operators that are barriers or have no lazy `SeqOp`).
fn wrap(recv: &Value, items: Vec<Value>) -> Value {
    if let Value::Seq(_) = recv {
        return seq_of(items);
    }
    Value::list(items)
}

fn build_like(recv: &Value, items: Vec<Value>) -> Value {
    if let Value::Seq(_) = recv {
        return seq_of(items);
    }
    if let Value::Str(_) = recv {
        let u: Vec<u16> = items.iter().filter_map(|v| if let Value::Char(c) = v { Some(*c) } else { None }).collect();
        return Value::Str(KStr::from_units(&u));
    }
    Value::list(items)
}

// --- predicates and searching ------------------------------------------------------------------

fn any(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "any")?;
    if a.get(0).is_none() {
        let mut it = iter(h, &r)?;
        return b(it.next(h)?.is_some());
    }
    let f = lam(h, &a, 0, "any")?;
    let mut it = iter(h, &r)?;
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        if truthy(h, &f, x)? {
            return b(true);
        }
    }
    b(false)
}

fn all(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "all")?;
    let f = lam(h, &a, 0, "all")?;
    let mut it = iter(h, &r)?;
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        if !truthy(h, &f, x)? {
            return b(false);
        }
    }
    b(true)
}

fn none(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "none")?;
    let mut it = iter(h, &r)?;
    if a.get(0).is_none() {
        return b(it.next(h)?.is_none());
    }
    let f = lam(h, &a, 0, "none")?;
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        if truthy(h, &f, x)? {
            return b(false);
        }
    }
    b(true)
}

fn count(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "count")?;
    if a.get(0).is_none() {
        match &r {
            Value::List(l) => return Ok(Value::Int(l.borrow().items.len() as i32)),
            Value::Set(l) => return Ok(Value::Int(l.borrow().items.len() as i32)),
            Value::Map(l) => return Ok(Value::Int(l.borrow().keys.len() as i32)),
            Value::Range(rg) => return Ok(Value::Int(range_len(rg) as i32)),
            Value::Str(k) => return Ok(Value::Int(k.len() as i32)),
            _ => {}
        }
        let mut it = iter(h, &r)?;
        let mut n = 0i32;
        while it.next(h)?.is_some() {
            h.tick(1)?;
            n = n.wrapping_add(1);
        }
        return Ok(Value::Int(n));
    }
    let f = lam(h, &a, 0, "count")?;
    let mut it = iter(h, &r)?;
    let mut n = 0i32;
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        if truthy(h, &f, x)? {
            n = n.wrapping_add(1);
        }
    }
    Ok(Value::Int(n))
}

/// `first` / `firstOrNull` / `find`.
fn first_impl(h: &mut dyn Host, a: &Args<'_>, what: &str, or_null: bool) -> Res<Value> {
    let r = recv(h, a, what)?;
    let pred = if a.get(0).is_some() { Some(lam(h, a, 0, what)?) } else { None };
    let mut it = iter(h, &r)?;
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        match &pred {
            None => return Ok(x),
            Some(f) => {
                if truthy(h, f, x.clone())? {
                    return Ok(x);
                }
            }
        }
    }
    if or_null {
        return Ok(Value::Null);
    }
    Err(nsee(h, if pred.is_some() { "Collection contains no element matching the predicate." } else { empty_msg(&r) }))
}

fn first(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    first_impl(h, &a, "first", false)
}

fn first_or_null(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    first_impl(h, &a, "firstOrNull", true)
}

fn find(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    first_impl(h, &a, "find", true)
}

/// `last` / `lastOrNull` / `findLast`: a list is searched from its end.
fn last_impl(h: &mut dyn Host, a: &Args<'_>, what: &str, or_null: bool) -> Res<Value> {
    let r = recv(h, a, what)?;
    let pred = if a.get(0).is_some() { Some(lam(h, a, 0, what)?) } else { None };
    let mut found: Option<Value> = None;
    if let (Value::List(l), true) = (&r, true) {
        let items = l.borrow().items.clone();
        for x in items.into_iter().rev() {
            h.tick(1)?;
            match &pred {
                None => {
                    found = Some(x);
                    break;
                }
                Some(f) => {
                    if truthy(h, f, x.clone())? {
                        found = Some(x);
                        break;
                    }
                }
            }
        }
    } else {
        let mut it = iter(h, &r)?;
        while let Some(x) = it.next(h)? {
            h.tick(1)?;
            match &pred {
                None => found = Some(x),
                Some(f) => {
                    if truthy(h, f, x.clone())? {
                        found = Some(x);
                    }
                }
            }
        }
    }
    match found {
        Some(x) => Ok(x),
        None if or_null => Ok(Value::Null),
        None => Err(nsee(h, if pred.is_some() { "List contains no element matching the predicate." } else { empty_msg(&r) })),
    }
}

fn last(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    last_impl(h, &a, "last", false)
}

fn last_or_null(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    last_impl(h, &a, "lastOrNull", true)
}

fn find_last(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    last_impl(h, &a, "findLast", true)
}

fn single_impl(h: &mut dyn Host, a: &Args<'_>, what: &str, or_null: bool) -> Res<Value> {
    let r = recv(h, a, what)?;
    let pred = if a.get(0).is_some() { Some(lam(h, a, 0, what)?) } else { None };
    let mut it = iter(h, &r)?;
    let mut found: Option<Value> = None;
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        let hit = match &pred {
            None => true,
            Some(f) => truthy(h, f, x.clone())?,
        };
        if hit {
            if found.is_some() {
                if or_null {
                    return Ok(Value::Null);
                }
                return Err(exc(h, "IllegalArgumentException", if pred.is_some() { "Collection contains more than one matching element." } else { "List has more than one element." }));
            }
            found = Some(x);
        }
    }
    match found {
        Some(x) => Ok(x),
        None if or_null => Ok(Value::Null),
        None => Err(nsee(h, if pred.is_some() { "Collection contains no element matching the predicate." } else { empty_msg(&r) })),
    }
}

fn single(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    single_impl(h, &a, "single", false)
}

fn single_or_null(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    single_impl(h, &a, "singleOrNull", true)
}

fn contains(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "contains")?;
    let x = a.arg(0);
    if let Value::Range(rg) = &r {
        if let Value::Int(i) = x {
            return b(range_has(rg, i));
        }
    }
    if let Value::Set(s) = &r {
        return b(set_find(h, s, &x)?.is_some());
    }
    let mut it = iter(h, &r)?;
    while let Some(e) = it.next(h)? {
        h.tick(1)?;
        if h.equals(&e, &x)? {
            return b(true);
        }
    }
    b(false)
}

fn range_has(r: &IntRange, x: i32) -> bool {
    let (f, l, st, x) = (r.first as i64, r.last as i64, r.step as i64, x as i64);
    if st > 0 {
        x >= f && x <= l && (x - f) % st == 0
    } else {
        x <= f && x >= l && (f - x) % (-st) == 0
    }
}

fn contains_all(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "containsAll")?;
    let others = { let o = need(h, &a, 0, "containsAll")?.clone(); elements(h, &o)? };
    let mine = elements(h, &r)?;
    for o in others {
        let mut hit = false;
        for m in &mine {
            if h.equals(m, &o)? {
                hit = true;
                break;
            }
        }
        if !hit {
            return b(false);
        }
    }
    b(true)
}

fn index_of(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "indexOf")?;
    let x = a.arg(0);
    let mut it = iter(h, &r)?;
    let mut i = 0i32;
    while let Some(e) = it.next(h)? {
        h.tick(1)?;
        if h.equals(&e, &x)? {
            return Ok(Value::Int(i));
        }
        i += 1;
    }
    Ok(Value::Int(-1))
}

fn last_index_of(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "lastIndexOf")?;
    let x = a.arg(0);
    let items = elements(h, &r)?;
    for (i, e) in items.iter().enumerate().rev() {
        h.tick(1)?;
        if h.equals(e, &x)? {
            return Ok(Value::Int(i as i32));
        }
    }
    Ok(Value::Int(-1))
}

fn index_of_first(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "indexOfFirst")?;
    let f = lam(h, &a, 0, "indexOfFirst")?;
    let mut it = iter(h, &r)?;
    let mut i = 0i32;
    while let Some(e) = it.next(h)? {
        h.tick(1)?;
        if truthy(h, &f, e)? {
            return Ok(Value::Int(i));
        }
        i += 1;
    }
    Ok(Value::Int(-1))
}

fn index_of_last(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "indexOfLast")?;
    let f = lam(h, &a, 0, "indexOfLast")?;
    let items = elements(h, &r)?;
    if let Value::List(_) = r {
        for (i, e) in items.iter().enumerate().rev() {
            h.tick(1)?;
            if truthy(h, &f, e.clone())? {
                return Ok(Value::Int(i as i32));
            }
        }
        return Ok(Value::Int(-1));
    }
    let mut res = -1;
    for (i, e) in items.into_iter().enumerate() {
        h.tick(1)?;
        if truthy(h, &f, e)? {
            res = i as i32;
        }
    }
    Ok(Value::Int(res))
}

fn first_not_null_of_or_null(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "firstNotNullOfOrNull")?;
    let f = lam(h, &a, 0, "firstNotNullOfOrNull")?;
    let mut it = iter(h, &r)?;
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        let v = h.invoke(&f, &[x])?;
        if !v.is_null() {
            return Ok(v);
        }
    }
    Ok(Value::Null)
}

// --- element access (lists) --------------------------------------------------------------------

fn list_items(h: &dyn Host, v: &Value, what: &str) -> Res<Rc<RefCell<ListVal>>> {
    match v {
        Value::List(l) => Ok(l.clone()),
        Value::Null => Err(npe(h, what)),
        _ => Err(unsup(h, format!("{what}: expected a List"))),
    }
}

fn ioobe(h: &dyn Host, i: i32, n: usize) -> crate::rulesrc::value::Unwind {
    exc(h, "IndexOutOfBoundsException", format!("Index {i} out of bounds for length {n}"))
}

fn get(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let l = list_items(h, this(h, &a, "get")?, "get")?;
    let i = int(h, need(h, &a, 0, "get")?, "get")?;
    let l = l.borrow();
    if i < 0 || i as usize >= l.items.len() {
        return Err(ioobe(h, i, l.items.len()));
    }
    Ok(l.items[i as usize].clone())
}

fn get_or_null(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let l = list_items(h, this(h, &a, "getOrNull")?, "getOrNull")?;
    let i = int(h, need(h, &a, 0, "getOrNull")?, "getOrNull")?;
    let l = l.borrow();
    Ok(if i < 0 { Value::Null } else { l.items.get(i as usize).cloned().unwrap_or(Value::Null) })
}

fn get_or_else(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let l = list_items(h, this(h, &a, "getOrElse")?, "getOrElse")?;
    let i = int(h, need(h, &a, 0, "getOrElse")?, "getOrElse")?;
    let f = lam(h, &a, 1, "getOrElse")?;
    let got = if i < 0 { None } else { l.borrow().items.get(i as usize).cloned() };
    match got {
        Some(v) => Ok(v),
        None => h.invoke(&f, &[Value::Int(i)]),
    }
}

fn element_at(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "elementAt")?;
    let i = int(h, need(h, &a, 0, "elementAt")?, "elementAt")?;
    let items = elements(h, &r)?;
    if i < 0 || i as usize >= items.len() {
        return Err(ioobe(h, i, items.len()));
    }
    Ok(items[i as usize].clone())
}

fn element_at_or_null(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "elementAtOrNull")?;
    let i = int(h, need(h, &a, 0, "elementAtOrNull")?, "elementAtOrNull")?;
    let items = elements(h, &r)?;
    Ok(if i < 0 { Value::Null } else { items.get(i as usize).cloned().unwrap_or(Value::Null) })
}

fn component(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let l = list_items(h, this(h, &a, "componentN")?, "componentN")?;
    let l = l.borrow();
    match l.items.get(a.data as usize) {
        Some(v) => Ok(v.clone()),
        None => Err(ioobe(h, a.data as i32, l.items.len())),
    }
}

fn size(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    Ok(Value::Int(match this(h, &a, "size")? {
        Value::List(l) => l.borrow().items.len(),
        Value::Set(l) => l.borrow().items.len(),
        Value::Map(l) => l.borrow().keys.len(),
        _ => return Err(unsup(h, "size: not a collection")),
    } as i32))
}

fn is_empty(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    b(match this(h, &a, "isEmpty")? {
        Value::List(l) => l.borrow().items.is_empty(),
        Value::Set(l) => l.borrow().items.is_empty(),
        Value::Map(l) => l.borrow().keys.is_empty(),
        _ => return Err(unsup(h, "isEmpty: not a collection")),
    })
}

fn is_not_empty(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    b(match this(h, &a, "isNotEmpty")? {
        Value::List(l) => !l.borrow().items.is_empty(),
        Value::Set(l) => !l.borrow().items.is_empty(),
        Value::Map(l) => !l.borrow().keys.is_empty(),
        _ => return Err(unsup(h, "isNotEmpty: not a collection")),
    })
}

fn last_index(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let l = list_items(h, this(h, &a, "lastIndex")?, "lastIndex")?;
    let n = l.borrow().items.len() as i32;
    Ok(Value::Int(n - 1))
}

fn indices(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let n = match this(h, &a, "indices")? {
        Value::List(l) => l.borrow().items.len(),
        Value::Set(l) => l.borrow().items.len(),
        _ => return Err(unsup(h, "indices: not a collection")),
    } as i32;
    Ok(Value::Range(IntRange { first: 0, last: n - 1, step: 1 }))
}

fn sub_list(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let l = list_items(h, this(h, &a, "subList")?, "subList")?;
    let (from, to) = (int(h, need(h, &a, 0, "subList")?, "subList")?, int(h, need(h, &a, 1, "subList")?, "subList")?);
    let l = l.borrow();
    if from < 0 || to as usize > l.items.len() {
        return Err(exc(h, "IndexOutOfBoundsException", format!("fromIndex: {from}, toIndex: {to}, size: {}", l.items.len())));
    }
    if from > to {
        return Err(exc(h, "IllegalArgumentException", format!("fromIndex({from}) > toIndex({to})")));
    }
    Ok(Value::list(l.items[from as usize..to as usize].to_vec()))
}

// --- transforming ------------------------------------------------------------------------------

fn for_each(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "forEach")?;
    let f = lam(h, &a, 0, "forEach")?;
    let mut it = iter(h, &r)?;
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        h.invoke(&f, &[x])?;
    }
    Ok(Value::Unit)
}

fn for_each_indexed(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "forEachIndexed")?;
    let f = lam(h, &a, 0, "forEachIndexed")?;
    let mut it = iter(h, &r)?;
    let mut i = 0i32;
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        h.invoke(&f, &[Value::Int(i), x])?;
        i += 1;
    }
    Ok(Value::Unit)
}

fn on_each(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "onEach")?;
    let f = lam(h, &a, 0, "onEach")?;
    let mut it = iter(h, &r)?;
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        h.invoke(&f, &[x])?;
    }
    Ok(r)
}

fn map(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "map")?;
    let f = lam(h, &a, 0, "map")?;
    if let Value::Seq(sq) = &r {
        return Ok(seq_with(sq, SeqOp::Map(f)));
    }
    let mut it = iter(h, &r)?;
    let mut out = Vec::new();
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        out.push(h.invoke(&f, &[x])?);
    }
    Ok(Value::list(out))
}

fn map_not_null(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "mapNotNull")?;
    let f = lam(h, &a, 0, "mapNotNull")?;
    if let Value::Seq(sq) = &r {
        return Ok(seq_with(sq, SeqOp::MapNotNull(f)));
    }
    let mut it = iter(h, &r)?;
    let mut out = Vec::new();
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        let v = h.invoke(&f, &[x])?;
        if !v.is_null() {
            out.push(v);
        }
    }
    Ok(Value::list(out))
}

fn map_indexed(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "mapIndexed")?;
    let f = lam(h, &a, 0, "mapIndexed")?;
    let mut it = iter(h, &r)?;
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        out.push(h.invoke(&f, &[Value::Int(i), x])?);
        i += 1;
    }
    Ok(wrap(&r, out))
}

fn map_indexed_not_null(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "mapIndexedNotNull")?;
    let f = lam(h, &a, 0, "mapIndexedNotNull")?;
    let mut it = iter(h, &r)?;
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        let v = h.invoke(&f, &[Value::Int(i), x])?;
        if !v.is_null() {
            out.push(v);
        }
        i += 1;
    }
    Ok(wrap(&r, out))
}

fn flat_map(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "flatMap")?;
    let f = lam(h, &a, 0, "flatMap")?;
    if let Value::Seq(sq) = &r {
        return Ok(seq_with(sq, SeqOp::FlatMap(f)));
    }
    let mut it = iter(h, &r)?;
    let mut out = Vec::new();
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        let v = h.invoke(&f, &[x])?;
        let items = elements(h, &v)?;
        if out.len() + items.len() > h.budgets().size as usize {
            return Err(size_stop(h));
        }
        out.extend(items);
    }
    Ok(Value::list(out))
}

fn flatten(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "flatten")?;
    let mut it = iter(h, &r)?;
    let mut out = Vec::new();
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        out.extend(elements(h, &x)?);
    }
    Ok(wrap(&r, out))
}

fn filter_impl(h: &mut dyn Host, a: &Args<'_>, what: &str, keep: bool) -> Res<Value> {
    let r = recv(h, a, what)?;
    let f = lam(h, a, 0, what)?;
    if let Value::Seq(sq) = &r {
        return Ok(seq_with(sq, if keep { SeqOp::Filter(f) } else { SeqOp::FilterNot(f) }));
    }
    let mut it = iter(h, &r)?;
    let mut out = Vec::new();
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        if truthy(h, &f, x.clone())? == keep {
            out.push(x);
        }
    }
    Ok(build_like(&r, out))
}

fn filter(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    filter_impl(h, &a, "filter", true)
}

fn filter_not(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    filter_impl(h, &a, "filterNot", false)
}

fn filter_indexed(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "filterIndexed")?;
    let f = lam(h, &a, 0, "filterIndexed")?;
    let mut it = iter(h, &r)?;
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        if truthy2(h, &f, Value::Int(i), x.clone())? {
            out.push(x);
        }
        i += 1;
    }
    Ok(build_like(&r, out))
}

fn filter_is_instance(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "filterIsInstance")?;
    let Some(ty) = a.type_args.first().copied() else { return Err(unsup(h, "filterIsInstance needs its type argument")) };
    if let Value::Seq(sq) = &r {
        return Ok(seq_with(sq, SeqOp::FilterIsInstance(ty)));
    }
    let mut it = iter(h, &r)?;
    let mut out = Vec::new();
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        if h.is_instance(&x, &ty) {
            out.push(x);
        }
    }
    Ok(Value::list(out))
}

fn filter_not_null(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "filterNotNull")?;
    if let Value::Seq(sq) = &r {
        return Ok(seq_with(sq, SeqOp::FilterIsInstance(crate::rulesrc::ir::Ty { class: crate::rulesrc::ir::ClassRef::Builtin(B::Any), nullable: false })));
    }
    let items = elements(h, &r)?;
    Ok(Value::list(items.into_iter().filter(|x| !x.is_null()).collect()))
}

fn with_index(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "withIndex")?;
    if let Value::Seq(sq) = &r {
        return Ok(seq_with(sq, SeqOp::WithIndex));
    }
    let items = elements(h, &r)?;
    Ok(Value::list(items.into_iter().enumerate().map(|(i, v)| indexed(i as i32, v)).collect()))
}

fn take_n(h: &mut dyn Host, a: &Args<'_>, what: &str) -> Res<i32> {
    let n = int(h, need(h, a, 0, what)?, what)?;
    if n < 0 {
        return Err(exc(h, "IllegalArgumentException", format!("Requested element count {n} is less than zero.")));
    }
    Ok(n)
}

fn take(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "take")?;
    let n = take_n(h, &a, "take")?;
    if let Value::Seq(sq) = &r {
        return Ok(seq_with(sq, SeqOp::Take(n as u32)));
    }
    let mut it = iter(h, &r)?;
    let mut out = Vec::new();
    while (out.len() as i32) < n {
        match it.next(h)? {
            Some(x) => out.push(x),
            None => break,
        }
    }
    Ok(build_like(&r, out))
}

fn drop(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "drop")?;
    let n = take_n(h, &a, "drop")?;
    if let Value::Seq(sq) = &r {
        return Ok(seq_with(sq, SeqOp::Drop(n as u32)));
    }
    let items = elements(h, &r)?;
    Ok(build_like(&r, items.into_iter().skip(n as usize).collect()))
}

fn take_last(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "takeLast")?;
    let n = take_n(h, &a, "takeLast")? as usize;
    let items = elements(h, &r)?;
    let k = items.len().saturating_sub(n);
    Ok(build_like(&r, items[k..].to_vec()))
}

fn drop_last(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "dropLast")?;
    let n = take_n(h, &a, "dropLast")? as usize;
    let items = elements(h, &r)?;
    let k = items.len().saturating_sub(n);
    Ok(build_like(&r, items[..k].to_vec()))
}

fn take_while(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "takeWhile")?;
    let f = lam(h, &a, 0, "takeWhile")?;
    if let Value::Seq(sq) = &r {
        return Ok(seq_with(sq, SeqOp::TakeWhile(f)));
    }
    let mut it = iter(h, &r)?;
    let mut out = Vec::new();
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        if !truthy(h, &f, x.clone())? {
            break;
        }
        out.push(x);
    }
    Ok(build_like(&r, out))
}

fn drop_while(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "dropWhile")?;
    let f = lam(h, &a, 0, "dropWhile")?;
    if let Value::Seq(sq) = &r {
        return Ok(seq_with(sq, SeqOp::DropWhile(f)));
    }
    let mut it = iter(h, &r)?;
    let mut out = Vec::new();
    let mut dropping = true;
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        if dropping && truthy(h, &f, x.clone())? {
            continue;
        }
        dropping = false;
        out.push(x);
    }
    Ok(build_like(&r, out))
}

fn drop_last_while(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "dropLastWhile")?;
    let f = lam(h, &a, 0, "dropLastWhile")?;
    let items = elements(h, &r)?;
    let mut end = items.len();
    while end > 0 {
        h.tick(1)?;
        if truthy(h, &f, items[end - 1].clone())? {
            end -= 1;
        } else {
            break;
        }
    }
    Ok(build_like(&r, items[..end].to_vec()))
}

fn take_last_while(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "takeLastWhile")?;
    let f = lam(h, &a, 0, "takeLastWhile")?;
    let items = elements(h, &r)?;
    let mut start = items.len();
    while start > 0 {
        h.tick(1)?;
        if truthy(h, &f, items[start - 1].clone())? {
            start -= 1;
        } else {
            break;
        }
    }
    Ok(build_like(&r, items[start..].to_vec()))
}

fn to_list(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "toList")?;
    Ok(Value::list(elements(h, &r)?))
}

fn to_mutable_list(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "toMutableList")?;
    Ok(Value::mutable_list(elements(h, &r)?))
}

fn to_set(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "toSet")?;
    let items = elements(h, &r)?;
    new_set(h, items, true)
}

fn to_mutable_set(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "toMutableSet")?;
    let items = elements(h, &r)?;
    new_set(h, items, false)
}

fn pair_parts(h: &dyn Host, v: &Value, what: &str) -> Res<(Value, Value)> {
    match v {
        Value::Pair(p) => Ok((p.0.clone(), p.1.clone())),
        Value::Host(o) => match o.as_any().downcast_ref::<super::EntryVal>() {
            Some(e) => Ok((e.key.clone(), e.value.clone())),
            None => Err(unsup(h, format!("{what}: expected a Pair"))),
        },
        Value::Null => Err(npe(h, what)),
        _ => Err(unsup(h, format!("{what}: expected a Pair"))),
    }
}

fn to_map(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "toMap")?;
    let items = elements(h, &r)?;
    let mut ps = Vec::new();
    for x in items {
        ps.push(pair_parts(h, &x, "toMap")?);
    }
    new_map(h, ps, true)
}

fn distinct(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "distinct")?;
    if let Value::Seq(sq) = &r {
        return Ok(seq_with(sq, SeqOp::Distinct));
    }
    let items = elements(h, &r)?;
    let s = new_set(h, items, false)?;
    { let v = elements(h, &s)?; Ok(wrap(&r, v)) }
}

fn distinct_by(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "distinctBy")?;
    let f = lam(h, &a, 0, "distinctBy")?;
    let keys = Rc::new(RefCell::new(crate::rulesrc::value::SetVal::default()));
    let mut it = iter(h, &r)?;
    let mut out = Vec::new();
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        let k = h.invoke(&f, &[x.clone()])?;
        if set_add(h, &keys, k)? {
            out.push(x);
        }
    }
    Ok(wrap(&r, out))
}

fn cmp_values(h: &mut dyn Host, x: &Value, y: &Value) -> Res<Ordering> {
    h.compare(x, y)
}

fn sorted(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "sorted")?;
    let items = elements(h, &r)?;
    { let v = sort_by(h, items, &mut |h, x, y| cmp_values(h, x, y))?; Ok(wrap(&r, v)) }
}

fn sorted_descending(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "sortedDescending")?;
    let items = elements(h, &r)?;
    { let v = sort_by(h, items, &mut |h, x, y| cmp_values(h, y, x))?; Ok(wrap(&r, v)) }
}

fn sorted_by_impl(h: &mut dyn Host, a: &Args<'_>, what: &str, desc: bool) -> Res<Value> {
    let r = recv(h, a, what)?;
    let f = lam(h, a, 0, what)?;
    let items = elements(h, &r)?;
    let mut keyed = Vec::with_capacity(items.len());
    for x in items {
        h.tick(1)?;
        let k = h.invoke(&f, &[x.clone()])?;
        keyed.push(Value::Pair(Rc::new((k, x))));
    }
    let sorted = sort_by(h, keyed, &mut |h, p, q| {
        let (Value::Pair(p), Value::Pair(q)) = (p, q) else { return Ok(Ordering::Equal) };
        if desc {
            h.compare(&q.0, &p.0)
        } else {
            h.compare(&p.0, &q.0)
        }
    })?;
    { let v: Vec<Value> = sorted.into_iter().filter_map(|p| if let Value::Pair(p) = p { Some(p.1.clone()) } else { None }).collect(); Ok(wrap(&r, v)) }
}

fn sorted_by(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    sorted_by_impl(h, &a, "sortedBy", false)
}

fn sorted_by_descending(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    sorted_by_impl(h, &a, "sortedByDescending", true)
}

fn reversed(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "reversed")?;
    let mut items = elements(h, &r)?;
    items.reverse();
    Ok(Value::list(items))
}

fn join_to_string(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "joinToString")?;
    let sep = match a.get(0) {
        Some(v) if !matches!(v, Value::Fun(_)) => kstr(h, v, "joinToString")?,
        _ => KStr::new(", "),
    };
    let text = |h: &mut dyn Host, i: usize, d: &str| -> Res<KStr> {
        match a.get(i) {
            Some(v) if !matches!(v, Value::Fun(_)) => kstr(h, v, "joinToString"),
            _ => Ok(KStr::new(d)),
        }
    };
    let prefix = text(h, 1, "")?;
    let postfix = text(h, 2, "")?;
    let limit = match a.get(3) {
        Some(v) => int(h, v, "joinToString")?,
        None => -1,
    };
    let truncated = text(h, 4, "...")?;
    let transform = (0..a.args.len()).rev().find_map(|i| match a.get(i) {
        Some(f @ Value::Fun(_)) => Some(f.clone()),
        _ => None,
    });
    let mut out: Vec<u16> = prefix.units().into_owned();
    let mut it = iter(h, &r)?;
    let mut n = 0i32;
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        n += 1;
        if n > 1 {
            out.extend_from_slice(&sep.units());
        }
        if limit < 0 || n <= limit {
            let s = match &transform {
                Some(f) => {
                    let v = h.invoke(f, &[x])?;
                    h.to_kstring(&v)?
                }
                None => h.to_kstring(&x)?,
            };
            out.extend_from_slice(&s.units());
            if out.len() > h.budgets().size as usize {
                return Err(size_stop(h));
            }
        } else {
            break;
        }
    }
    if limit >= 0 && n > limit {
        out.extend_from_slice(&truncated.units());
    }
    out.extend_from_slice(&postfix.units());
    Ok(Value::Str(KStr::from_units(&out)))
}

fn fold(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "fold")?;
    let mut acc = a.arg(0);
    let f = lam(h, &a, 1, "fold")?;
    let mut it = iter(h, &r)?;
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        acc = h.invoke(&f, &[acc, x])?;
    }
    Ok(acc)
}

fn reduce_impl(h: &mut dyn Host, a: &Args<'_>, what: &str, or_null: bool) -> Res<Value> {
    let r = recv(h, a, what)?;
    let f = lam(h, a, 0, what)?;
    let mut it = iter(h, &r)?;
    let Some(mut acc) = it.next(h)? else {
        return if or_null { Ok(Value::Null) } else { Err(exc(h, "UnsupportedOperationException", "Empty collection can't be reduced.")) };
    };
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        acc = h.invoke(&f, &[acc, x])?;
    }
    Ok(acc)
}

fn reduce(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    reduce_impl(h, &a, "reduce", false)
}

fn reduce_or_null(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    reduce_impl(h, &a, "reduceOrNull", true)
}

fn add_nums(h: &mut dyn Host, acc: Value, x: &Value) -> Res<Value> {
    Ok(match (acc, x) {
        (Value::Int(p), Value::Int(q)) => Value::Int(p.wrapping_add(*q)),
        (Value::Long(p), Value::Long(q)) => Value::Long(p.wrapping_add(*q)),
        (Value::Double(p), Value::Double(q)) => Value::Double(p + q),
        _ => return Err(unsup(h, "sum of mixed or non-numeric elements")),
    })
}

fn sum(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "sum")?;
    let items = elements(h, &r)?;
    let Some(first) = items.first() else { return Err(unsup(h, "sum of an empty collection: its element type is not known at run time")) };
    let mut acc = match first {
        Value::Int(_) => Value::Int(0),
        Value::Long(_) => Value::Long(0),
        Value::Double(_) => Value::Double(0.0),
        _ => return Err(unsup(h, "sum of non-numeric elements")),
    };
    for x in &items {
        acc = add_nums(h, acc, x)?;
    }
    Ok(acc)
}

fn sum_of(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "sumOf")?;
    let f = lam(h, &a, 0, "sumOf")?;
    let mut it = iter(h, &r)?;
    let mut acc: Option<Value> = None;
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        let v = h.invoke(&f, &[x])?;
        acc = Some(match acc {
            None => match &v {
                Value::Int(_) | Value::Long(_) | Value::Double(_) => v,
                _ => return Err(unsup(h, "sumOf: non-numeric selector result")),
            },
            Some(p) => add_nums(h, p, &v)?,
        });
    }
    acc.ok_or_else(|| unsup(h, "sumOf over an empty collection: the lambda's result type is not known at run time"))
}

fn extreme(h: &mut dyn Host, items: Vec<Value>, want: Ordering) -> Res<Option<Value>> {
    let mut best: Option<Value> = None;
    for x in items {
        h.tick(1)?;
        best = Some(match best {
            None => x,
            Some(cur) => {
                if h.compare(&x, &cur)? == want {
                    x
                } else {
                    cur
                }
            }
        });
    }
    Ok(best)
}

fn max_or_null(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "maxOrNull")?;
    let items = elements(h, &r)?;
    Ok(extreme(h, items, Ordering::Greater)?.unwrap_or(Value::Null))
}

fn min_or_null(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "minOrNull")?;
    let items = elements(h, &r)?;
    Ok(extreme(h, items, Ordering::Less)?.unwrap_or(Value::Null))
}

fn max(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "max")?;
    let items = elements(h, &r)?;
    match extreme(h, items, Ordering::Greater)? {
        Some(v) => Ok(v),
        None => Err(nsee(h, "List is empty.")),
    }
}

fn min(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "min")?;
    let items = elements(h, &r)?;
    match extreme(h, items, Ordering::Less)? {
        Some(v) => Ok(v),
        None => Err(nsee(h, "List is empty.")),
    }
}

fn extreme_by(h: &mut dyn Host, a: &Args<'_>, what: &str, want: Ordering, or_null: bool) -> Res<Value> {
    let r = recv(h, a, what)?;
    let f = lam(h, a, 0, what)?;
    let mut it = iter(h, &r)?;
    let mut best: Option<(Value, Value)> = None;
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        let k = h.invoke(&f, &[x.clone()])?;
        best = Some(match best {
            None => (k, x),
            Some((bk, bx)) => {
                if h.compare(&k, &bk)? == want {
                    (k, x)
                } else {
                    (bk, bx)
                }
            }
        });
    }
    match best {
        Some((_, x)) => Ok(x),
        None if or_null => Ok(Value::Null),
        None => Err(nsee(h, "List is empty.")),
    }
}

fn max_by_or_null(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    extreme_by(h, &a, "maxByOrNull", Ordering::Greater, true)
}

fn min_by_or_null(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    extreme_by(h, &a, "minByOrNull", Ordering::Less, true)
}

fn max_by(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    extreme_by(h, &a, "maxBy", Ordering::Greater, false)
}

fn min_by(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    extreme_by(h, &a, "minBy", Ordering::Less, false)
}

fn extreme_of(h: &mut dyn Host, a: &Args<'_>, what: &str, want: Ordering, or_null: bool) -> Res<Value> {
    let r = recv(h, a, what)?;
    let f = lam(h, a, 0, what)?;
    let mut it = iter(h, &r)?;
    let mut best: Option<Value> = None;
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        let k = h.invoke(&f, &[x])?;
        best = Some(match best {
            None => k,
            Some(c) => {
                if h.compare(&k, &c)? == want {
                    k
                } else {
                    c
                }
            }
        });
    }
    match best {
        Some(b) => Ok(b),
        None if or_null => Ok(Value::Null),
        None => Err(nsee(h, "List is empty.")),
    }
}

fn max_of_or_null(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    extreme_of(h, &a, "maxOfOrNull", Ordering::Greater, true)
}

fn min_of_or_null(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    extreme_of(h, &a, "minOfOrNull", Ordering::Less, true)
}

fn max_of(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    extreme_of(h, &a, "maxOf", Ordering::Greater, false)
}

fn min_of(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    extreme_of(h, &a, "minOf", Ordering::Less, false)
}

fn group_by(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "groupBy")?;
    let kf = lam(h, &a, 0, "groupBy")?;
    let vf = match a.get(1) {
        Some(f @ Value::Fun(_)) => Some(f.clone()),
        _ => None,
    };
    let m = match new_map(h, vec![], false)? {
        Value::Map(m) => m,
        _ => unreachable!(),
    };
    let mut it = iter(h, &r)?;
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        let k = h.invoke(&kf, &[x.clone()])?;
        let v = match &vf {
            Some(f) => h.invoke(f, &[x])?,
            None => x,
        };
        match map_find(h, &m, &k)? {
            Some(i) => {
                if let Value::List(l) = &m.borrow().values[i] {
                    l.borrow_mut().items.push(v);
                }
            }
            None => {
                map_put(h, &m, k, Value::mutable_list(vec![v]))?;
            }
        }
    }
    // `Map<K, List<V>>`: read-only to Kotlin, the lists too, once built.
    let mut mm = m.borrow_mut();
    mm.read_only = true;
    for v in &mm.values {
        if let Value::List(l) = v {
            l.borrow_mut().read_only = true;
        }
    }
    std::mem::drop(mm);
    Ok(Value::Map(m))
}

fn associate(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "associate")?;
    let f = lam(h, &a, 0, "associate")?;
    let mut it = iter(h, &r)?;
    let mut ps = Vec::new();
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        let p = h.invoke(&f, &[x])?;
        ps.push(pair_parts(h, &p, "associate")?);
    }
    // `Map<K, V>`: read-only to Kotlin (nothing writes it without a cast, which stops).
    new_map(h, ps, true)
}

fn associate_by(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "associateBy")?;
    let kf = lam(h, &a, 0, "associateBy")?;
    let vf = match a.get(1) {
        Some(f @ Value::Fun(_)) => Some(f.clone()),
        _ => None,
    };
    let mut it = iter(h, &r)?;
    let mut ps = Vec::new();
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        let k = h.invoke(&kf, &[x.clone()])?;
        let v = match &vf {
            Some(f) => h.invoke(f, &[x])?,
            None => x,
        };
        ps.push((k, v));
    }
    // `Map<K, V>`: read-only to Kotlin (nothing writes it without a cast, which stops).
    new_map(h, ps, true)
}

fn associate_with(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "associateWith")?;
    let f = lam(h, &a, 0, "associateWith")?;
    let mut it = iter(h, &r)?;
    let mut ps = Vec::new();
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        let v = h.invoke(&f, &[x.clone()])?;
        ps.push((x, v));
    }
    // `Map<K, V>`: read-only to Kotlin (nothing writes it without a cast, which stops).
    new_map(h, ps, true)
}

fn partition(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "partition")?;
    let f = lam(h, &a, 0, "partition")?;
    let mut it = iter(h, &r)?;
    let (mut yes, mut no) = (Vec::new(), Vec::new());
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        if truthy(h, &f, x.clone())? {
            yes.push(x);
        } else {
            no.push(x);
        }
    }
    // a sequence partitions into two lists
    let mk = |v: Vec<Value>| if matches!(r, Value::Seq(_)) { Value::list(v) } else { build_like(&r, v) };
    Ok(Value::Pair(Rc::new((mk(yes), mk(no)))))
}

fn chunked(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "chunked")?;
    let n = int(h, need(h, &a, 0, "chunked")?, "chunked")?;
    if n <= 0 {
        return Err(exc(h, "IllegalArgumentException", format!("size {n} must be greater than zero.")));
    }
    let items = elements(h, &r)?;
    let f = match a.get(1) {
        Some(f @ Value::Fun(_)) => Some(f.clone()),
        _ => None,
    };
    let mut out = Vec::new();
    for c in items.chunks(n as usize) {
        let l = if let Value::Str(_) = &r { build_like(&r, c.to_vec()) } else { Value::list(c.to_vec()) };
        out.push(match &f {
            Some(f) => h.invoke(f, &[l])?,
            None => l,
        });
    }
    Ok(wrap(&r, out))
}

fn zip(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "zip")?;
    let xs = elements(h, &r)?;
    let ys = { let o = need(h, &a, 0, "zip")?.clone(); elements(h, &o)? };
    let f = match a.get(1) {
        Some(f @ Value::Fun(_)) => Some(f.clone()),
        _ => None,
    };
    let mut out = Vec::new();
    for (x, y) in xs.into_iter().zip(ys) {
        out.push(match &f {
            Some(f) => h.invoke(f, &[x, y])?,
            None => Value::Pair(Rc::new((x, y))),
        });
    }
    Ok(wrap(&r, out))
}

fn zip_with_next(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "zipWithNext")?;
    let xs = elements(h, &r)?;
    let f = match a.get(0) {
        Some(f @ Value::Fun(_)) => Some(f.clone()),
        _ => None,
    };
    let mut out = Vec::new();
    for w in xs.windows(2) {
        out.push(match &f {
            Some(f) => h.invoke(f, &[w[0].clone(), w[1].clone()])?,
            None => Value::Pair(Rc::new((w[0].clone(), w[1].clone()))),
        });
    }
    Ok(wrap(&r, out))
}

/// Whether a value stands for several elements when passed to `plus` / `minus`.
fn is_multi(v: &Value) -> bool {
    matches!(v, Value::List(_) | Value::Set(_) | Value::Seq(_) | Value::Range(_))
}

fn elems_are_multi(items: &[Value]) -> bool {
    items.iter().any(is_multi)
}

fn plus_impl(h: &mut dyn Host, a: &Args<'_>, set: bool) -> Res<Value> {
    let r = recv(h, a, "plus")?;
    let mut items = elements(h, &r)?;
    let x = a.arg(0);
    if is_multi(&x) {
        if elems_are_multi(&items) {
            return Err(unsup(h, "plus: an element or a collection of elements (static overload) cannot be told apart"));
        }
        items.extend(elements(h, &x)?);
    } else {
        items.push(x);
    }
    if set {
        new_set(h, items, true)
    } else {
        Ok(Value::list(items))
    }
}

fn plus_list(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    plus_impl(h, &a, false)
}

fn plus_set(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    plus_impl(h, &a, true)
}

fn minus_impl(h: &mut dyn Host, a: &Args<'_>, set: bool) -> Res<Value> {
    let r = recv(h, a, "minus")?;
    let items = elements(h, &r)?;
    let x = a.arg(0);
    let mut out = Vec::new();
    if is_multi(&x) {
        if elems_are_multi(&items) {
            return Err(unsup(h, "minus: an element or a collection of elements (static overload) cannot be told apart"));
        }
        let rem = elements(h, &x)?;
        'outer: for it in items {
            for y in &rem {
                if h.equals(&it, y)? {
                    continue 'outer;
                }
            }
            out.push(it);
        }
    } else {
        let mut removed = false;
        for it in items {
            if !removed && h.equals(&it, &x)? {
                removed = true;
                continue;
            }
            out.push(it);
        }
    }
    if set {
        new_set(h, out, true)
    } else {
        Ok(Value::list(out))
    }
}

fn minus_list(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    minus_impl(h, &a, false)
}

fn minus_set(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    minus_impl(h, &a, true)
}

fn union(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "union")?;
    let mut items = elements(h, &r)?;
    items.extend({ let o = need(h, &a, 0, "union")?.clone(); elements(h, &o)? });
    new_set(h, items, false)
}

fn intersect(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "intersect")?;
    let mine = elements(h, &r)?;
    let other = { let o = need(h, &a, 0, "intersect")?.clone(); elements(h, &o)? };
    let mut out = Vec::new();
    for x in mine {
        for y in &other {
            if h.equals(&x, y)? {
                out.push(x);
                break;
            }
        }
    }
    new_set(h, out, false)
}

fn subtract(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "subtract")?;
    let mine = elements(h, &r)?;
    let other = { let o = need(h, &a, 0, "subtract")?.clone(); elements(h, &o)? };
    let mut out = Vec::new();
    'o: for x in mine {
        for y in &other {
            if h.equals(&x, y)? {
                continue 'o;
            }
        }
        out.push(x);
    }
    new_set(h, out, false)
}

fn as_sequence(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = recv(h, &a, "asSequence")?;
    if let Value::Seq(_) = r {
        return Ok(r);
    }
    Ok(seq_of(elements(h, &r)?))
}



fn component_f(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    component(h, a)
}


pub fn register(t: &mut Table) {
    // predicates, searching
    ext(ALL3, "any", 0, 1, any).inl().add(t);
    ext(ALL3, "all", 1, 1, all).inl().add(t);
    ext(ALL3, "none", 0, 1, none).inl().add(t);
    ext(ALL3, "count", 0, 1, count).inl().add(t);
    ext(ISC, "first", 0, 1, first).inl().d("NoSuchElementException when empty").add(t);
    ext(ISC, "firstOrNull", 0, 1, first_or_null).inl().add(t);
    ext(ISC, "find", 1, 1, find).inl().add(t);
    ext(ISC, "last", 0, 1, last).inl().d("a list is searched from its end").add(t);
    ext(ISC, "lastOrNull", 0, 1, last_or_null).inl().add(t);
    ext(ISC, "findLast", 1, 1, find_last).inl().add(t);
    ext(ISC, "single", 0, 1, single).inl().add(t);
    ext(ISC, "singleOrNull", 0, 1, single_or_null).inl().add(t);
    mem(&[B::Collection], "contains", 1, 1, contains).d("`x in list`").add(t);
    ext(&[B::Sequence], "contains", 1, 1, contains).add(t);
    ext(ITER, "containsAll", 1, 1, contains_all).add(t);
    ext(IS, "indexOf", 1, 1, index_of).add(t);
    ext(IS, "lastIndexOf", 1, 1, last_index_of).add(t);
    ext(ISC, "indexOfFirst", 1, 1, index_of_first).inl().add(t);
    ext(ISC, "indexOfLast", 1, 1, index_of_last).inl().add(t);
    ext(IS, "firstNotNullOfOrNull", 1, 1, first_not_null_of_or_null).inl().add(t);
    // element access
    mem(&[B::List], "get", 1, 1, get).d("IndexOutOfBoundsException").add(t);
    ext(&[B::List], "getOrNull", 1, 1, get_or_null).add(t);
    ext(&[B::List], "getOrElse", 2, 2, get_or_else).inl().add(t);
    ext(IS, "elementAt", 1, 1, element_at).add(t);
    ext(IS, "elementAtOrNull", 1, 1, element_at_or_null).add(t);
    for (i, n) in ["component1", "component2", "component3", "component4", "component5"].into_iter().enumerate() {
        ext(&[B::List], n, 0, 0, component_f).data(i as u32).add(t);
    }
    prop(COLL, "size", size).add(t);
    mem(COLL, "isEmpty", 0, 0, is_empty).add(t);
    ext(COLL, "isNotEmpty", 0, 0, is_not_empty).add(t);
    eprop(&[B::List], "lastIndex", last_index).add(t);
    eprop(COLL, "indices", indices).add(t);
    mem(&[B::List], "subList", 2, 2, sub_list).add(t);
    // transforming
    ext(ISC, "forEach", 1, 1, for_each).inl().add(t);
    ext(IS, "forEachIndexed", 1, 1, for_each_indexed).inl().add(t);
    ext(ITER, "onEach", 1, 1, on_each).inl().add(t);
    ext(ALL3, "map", 1, 1, map).inl().add(t);
    ext(ALL3, "mapNotNull", 1, 1, map_not_null).inl().add(t);
    ext(ISC, "mapIndexed", 1, 1, map_indexed).inl().add(t);
    ext(IS, "mapIndexedNotNull", 1, 1, map_indexed_not_null).inl().add(t);
    ext(ALL3, "flatMap", 1, 1, flat_map).inl().add(t);
    ext(IS, "flatten", 0, 0, flatten).add(t);
    ext(&[B::Iterable, B::Sequence, B::CharSequence], "filter", 1, 1, filter).inl().add(t);
    ext(&[B::Iterable, B::Sequence, B::CharSequence], "filterNot", 1, 1, filter_not).inl().add(t);
    ext(IS, "filterIndexed", 1, 1, filter_indexed).inl().add(t);
    ext(IS, "filterIsInstance", 0, 0, filter_is_instance).d("reified: the call's type argument").add(t);
    ext(IS, "filterNotNull", 0, 0, filter_not_null).add(t);
    ext(IS, "withIndex", 0, 0, with_index).add(t);
    ext(ISC, "take", 1, 1, take).add(t);
    ext(ISC, "drop", 1, 1, drop).add(t);
    ext(&[B::Iterable, B::CharSequence], "takeLast", 1, 1, take_last).add(t);
    ext(&[B::Iterable, B::CharSequence], "dropLast", 1, 1, drop_last).add(t);
    ext(ISC, "takeWhile", 1, 1, take_while).inl().add(t);
    ext(ISC, "dropWhile", 1, 1, drop_while).inl().add(t);
    ext(&[B::Iterable, B::CharSequence], "dropLastWhile", 1, 1, drop_last_while).inl().add(t);
    ext(&[B::Iterable, B::CharSequence], "takeLastWhile", 1, 1, take_last_while).inl().add(t);
    ext(ISC, "toList", 0, 0, to_list).add(t);
    ext(ISC, "toMutableList", 0, 0, to_mutable_list).add(t);
    ext(ISC, "toSet", 0, 0, to_set).add(t);
    ext(IS, "toMutableSet", 0, 0, to_mutable_set).add(t);
    ext(IS, "toMap", 0, 0, to_map).add(t);
    ext(IS, "distinct", 0, 0, distinct).add(t);
    ext(IS, "distinctBy", 1, 1, distinct_by).inl().add(t);
    ext(IS, "sorted", 0, 0, sorted).add(t);
    ext(IS, "sortedDescending", 0, 0, sorted_descending).add(t);
    ext(IS, "sortedBy", 1, 1, sorted_by).inl().add(t);
    ext(IS, "sortedByDescending", 1, 1, sorted_by_descending).inl().add(t);
    ext(ITER, "reversed", 0, 0, reversed).add(t);
    ext(IS, "joinToString", 0, 6, join_to_string).p(&["separator", "prefix", "postfix", "limit", "truncated", "transform"]).inl().d("a trailing lambda is `transform`").add(t);
    ext(ISC, "fold", 2, 2, fold).inl().add(t);
    ext(ISC, "reduce", 1, 1, reduce).inl().add(t);
    ext(ISC, "reduceOrNull", 1, 1, reduce_or_null).inl().add(t);
    ext(IS, "sum", 0, 0, sum).d("an empty collection stops: its element type is unknown").add(t);
    ext(IS, "sumOf", 1, 1, sum_of).inl().d("an empty collection stops").add(t);
    ext(IS, "maxOrNull", 0, 0, max_or_null).add(t);
    ext(IS, "minOrNull", 0, 0, min_or_null).add(t);
    ext(IS, "max", 0, 0, max).add(t);
    ext(IS, "min", 0, 0, min).add(t);
    ext(IS, "maxByOrNull", 1, 1, max_by_or_null).inl().add(t);
    ext(IS, "minByOrNull", 1, 1, min_by_or_null).inl().add(t);
    ext(IS, "maxBy", 1, 1, max_by).inl().add(t);
    ext(IS, "minBy", 1, 1, min_by).inl().add(t);
    ext(IS, "maxOf", 1, 1, max_of).inl().add(t);
    ext(IS, "minOf", 1, 1, min_of).inl().add(t);
    ext(IS, "maxOfOrNull", 1, 1, max_of_or_null).inl().add(t);
    ext(IS, "minOfOrNull", 1, 1, min_of_or_null).inl().add(t);
    ext(IS, "groupBy", 1, 2, group_by).inl().add(t);
    ext(ISC, "associate", 1, 1, associate).inl().add(t);
    ext(ISC, "associateBy", 1, 2, associate_by).inl().add(t);
    ext(IS, "associateWith", 1, 1, associate_with).inl().add(t);
    ext(ISC, "partition", 1, 1, partition).inl().add(t);
    ext(ISC, "chunked", 1, 2, chunked).inl().add(t);
    ext(IS, "zip", 1, 2, zip).inl().add(t);
    ext(IS, "zipWithNext", 0, 1, zip_with_next).inl().add(t);
    ext(&[B::List], "plus", 1, 1, plus_list).d("an element or a collection of elements").add(t);
    ext(&[B::Set], "plus", 1, 1, plus_set).add(t);
    ext(&[B::List], "minus", 1, 1, minus_list).add(t);
    ext(&[B::Set], "minus", 1, 1, minus_set).add(t);
    ext(ITER, "union", 1, 1, union).add(t);
    ext(ITER, "intersect", 1, 1, intersect).add(t);
    ext(ITER, "subtract", 1, 1, subtract).add(t);
    ext(&[B::Iterable], "asSequence", 0, 0, as_sequence).d("over a snapshot of the elements").add(t);
    ext(&[B::Sequence], "asSequence", 0, 0, as_sequence).add(t);
    super::mutation::register(t);
}
