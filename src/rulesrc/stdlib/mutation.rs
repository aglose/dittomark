//! Mutable collections (`add`, `remove`, `clear`, `sort`, ...) and the constructors of lists,
//! sets and maps (`listOf`, `mutableListOf`, `emptyList`, `ArrayList()`, `buildList { }`).
//! A write to a read-only collection is `UnsupportedOperationException`; `hashSetOf` / `HashMap()`
//! are refused (`hash-order`: iteration order is Java's hash order, which is not modelled).

use super::util::*;
use super::{ctor, ext, mem, top, COLLECTIONS};
use crate::rulesrc::allow::{Args, BuiltinClass as B, Host, Table};
use crate::rulesrc::spec::RefusalKind;
use crate::rulesrc::value::{ListVal, MapVal, Res, SetVal, Value};
use std::cell::RefCell;
use std::cmp::Ordering;
use std::rc::Rc;

const ML: &[B] = &[B::MutableList];
const MS: &[B] = &[B::MutableSet];
const MC: &[B] = &[B::MutableList, B::MutableSet];

fn uoe(h: &dyn Host) -> crate::rulesrc::value::Unwind {
    exc(h, "UnsupportedOperationException", "the collection is read-only")
}

fn the_list(h: &dyn Host, a: &Args<'_>, what: &str) -> Res<Rc<RefCell<ListVal>>> {
    match this(h, a, what)? {
        Value::List(l) => {
            if l.borrow().read_only {
                return Err(uoe(h));
            }
            Ok(l.clone())
        }
        _ => Err(unsup(h, format!("{what}: expected a MutableList"))),
    }
}

enum Coll {
    List(Rc<RefCell<ListVal>>),
    Set(Rc<RefCell<SetVal>>),
}

fn the_coll(h: &dyn Host, a: &Args<'_>, what: &str) -> Res<Coll> {
    match this(h, a, what)? {
        Value::List(l) => {
            if l.borrow().read_only {
                return Err(uoe(h));
            }
            Ok(Coll::List(l.clone()))
        }
        Value::Set(s) => {
            if s.borrow().read_only {
                return Err(uoe(h));
            }
            Ok(Coll::Set(s.clone()))
        }
        _ => Err(unsup(h, format!("{what}: expected a mutable collection"))),
    }
}

fn add(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    match the_coll(h, &a, "add")? {
        Coll::Set(s) => Ok(Value::Bool(set_add(h, &s, a.arg(0))?)),
        Coll::List(l) => {
            if a.args.len() == 2 {
                let i = int(h, need(h, &a, 0, "add")?, "add")?;
                let n = l.borrow().items.len();
                if i < 0 || i as usize > n {
                    return Err(exc(h, "IndexOutOfBoundsException", format!("Index: {i}, Size: {n}")));
                }
                l.borrow_mut().items.insert(i as usize, a.arg(1));
                return Ok(Value::Unit);
            }
            if l.borrow().items.len() >= h.budgets().size as usize {
                return Err(size_stop(h));
            }
            l.borrow_mut().items.push(a.arg(0));
            Ok(Value::Bool(true))
        }
    }
}

fn add_all(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let c = the_coll(h, &a, "addAll")?;
    let (at, src) = if a.args.len() == 2 { (Some(int(h, need(h, &a, 0, "addAll")?, "addAll")?), a.arg(1)) } else { (None, a.arg(0)) };
    let items = elements(h, &src)?;
    match c {
        Coll::Set(s) => {
            let mut changed = false;
            for x in items {
                changed |= set_add(h, &s, x)?;
            }
            Ok(Value::Bool(changed))
        }
        Coll::List(l) => {
            let changed = !items.is_empty();
            let n = l.borrow().items.len();
            if n + items.len() > h.budgets().size as usize {
                return Err(size_stop(h));
            }
            match at {
                None => l.borrow_mut().items.extend(items),
                Some(i) => {
                    if i < 0 || i as usize > n {
                        return Err(exc(h, "IndexOutOfBoundsException", format!("Index: {i}, Size: {n}")));
                    }
                    let tail = l.borrow_mut().items.split_off(i as usize);
                    let mut lm = l.borrow_mut();
                    lm.items.extend(items);
                    lm.items.extend(tail);
                }
            }
            Ok(Value::Bool(changed))
        }
    }
}

fn remove_one(h: &mut dyn Host, c: &Coll, x: &Value) -> Res<bool> {
    match c {
        Coll::Set(s) => match set_find(h, s, x)? {
            Some(i) => {
                let mut sm = s.borrow_mut();
                sm.items.remove(i);
                sm.hashes.remove(i);
                Ok(true)
            }
            None => Ok(false),
        },
        Coll::List(l) => {
            let items = l.borrow().items.clone();
            for (i, it) in items.iter().enumerate() {
                if h.equals(it, x)? {
                    l.borrow_mut().items.remove(i);
                    return Ok(true);
                }
            }
            Ok(false)
        }
    }
}

fn remove(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let c = the_coll(h, &a, "remove")?;
    Ok(Value::Bool(remove_one(h, &c, &a.arg(0))?))
}

fn remove_at(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let l = the_list(h, &a, "removeAt")?;
    let i = int(h, need(h, &a, 0, "removeAt")?, "removeAt")?;
    let n = l.borrow().items.len();
    if i < 0 || i as usize >= n {
        return Err(exc(h, "IndexOutOfBoundsException", format!("Index {i} out of bounds for length {n}")));
    }
    let r = l.borrow_mut().items.remove(i as usize);
    Ok(r)
}

fn filter_in_place(h: &mut dyn Host, c: &Coll, keep: &mut dyn FnMut(&mut dyn Host, &Value) -> Res<bool>) -> Res<bool> {
    let items = match c {
        Coll::List(l) => l.borrow().items.clone(),
        Coll::Set(s) => s.borrow().items.clone(),
    };
    let mut flags = Vec::with_capacity(items.len());
    for x in &items {
        h.tick(1)?;
        flags.push(keep(h, x)?);
    }
    let changed = flags.iter().any(|k| !k);
    match c {
        Coll::List(l) => {
            l.borrow_mut().items = items.into_iter().zip(&flags).filter(|(_, k)| **k).map(|(x, _)| x).collect();
        }
        Coll::Set(s) => {
            let hashes = s.borrow().hashes.clone();
            let mut sm = s.borrow_mut();
            sm.items = items.into_iter().zip(&flags).filter(|(_, k)| **k).map(|(x, _)| x).collect();
            sm.hashes = hashes.into_iter().zip(&flags).filter(|(_, k)| **k).map(|(x, _)| x).collect();
        }
    }
    Ok(changed)
}

fn remove_all(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let c = the_coll(h, &a, "removeAll")?;
    let arg = need(h, &a, 0, "removeAll")?.clone();
    let changed = if let Value::Fun(_) = arg {
        filter_in_place(h, &c, &mut |h, x| Ok(!truthy(h, &arg, x.clone())?))?
    } else {
        let rem = elements(h, &arg)?;
        filter_in_place(h, &c, &mut |h, x| {
            for y in &rem {
                if h.equals(x, y)? {
                    return Ok(false);
                }
            }
            Ok(true)
        })?
    };
    Ok(Value::Bool(changed))
}

fn retain_all(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let c = the_coll(h, &a, "retainAll")?;
    let arg = need(h, &a, 0, "retainAll")?.clone();
    let changed = if let Value::Fun(_) = arg {
        filter_in_place(h, &c, &mut |h, x| truthy(h, &arg, x.clone()))?
    } else {
        let keep = elements(h, &arg)?;
        filter_in_place(h, &c, &mut |h, x| {
            for y in &keep {
                if h.equals(x, y)? {
                    return Ok(true);
                }
            }
            Ok(false)
        })?
    };
    Ok(Value::Bool(changed))
}

fn remove_if(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let c = the_coll(h, &a, "removeIf")?;
    let f = need(h, &a, 0, "removeIf")?.clone();
    Ok(Value::Bool(filter_in_place(h, &c, &mut |h, x| Ok(!truthy(h, &f, x.clone())?))?))
}

fn clear(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    match this(h, &a, "clear")? {
        Value::List(l) => {
            if l.borrow().read_only {
                return Err(uoe(h));
            }
            l.borrow_mut().items.clear();
        }
        Value::Set(s) => {
            if s.borrow().read_only {
                return Err(uoe(h));
            }
            let mut sm = s.borrow_mut();
            sm.items.clear();
            sm.hashes.clear();
        }
        Value::Map(m) => {
            if m.borrow().read_only {
                return Err(uoe(h));
            }
            let mut mm = m.borrow_mut();
            mm.keys.clear();
            mm.values.clear();
            mm.hashes.clear();
        }
        _ => return Err(unsup(h, "clear: expected a mutable collection")),
    }
    Ok(Value::Unit)
}

fn set(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let l = the_list(h, &a, "set")?;
    let i = int(h, need(h, &a, 0, "set")?, "set")?;
    let n = l.borrow().items.len();
    if i < 0 || i as usize >= n {
        return Err(exc(h, "IndexOutOfBoundsException", format!("Index {i} out of bounds for length {n}")));
    }
    let r = std::mem::replace(&mut l.borrow_mut().items[i as usize], a.arg(1));
    Ok(r)
}

fn remove_first_impl(h: &mut dyn Host, a: &Args<'_>, first: bool, or_null: bool) -> Res<Value> {
    let l = the_list(h, a, "removeFirst")?;
    let mut lm = l.borrow_mut();
    if lm.items.is_empty() {
        drop(lm);
        return if or_null { Ok(Value::Null) } else { Err(exc(h, "NoSuchElementException", "List is empty.")) };
    }
    Ok(if first { lm.items.remove(0) } else { lm.items.pop().unwrap_or(Value::Null) })
}

fn remove_first(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    remove_first_impl(h, &a, true, false)
}

fn remove_last(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    remove_first_impl(h, &a, false, false)
}

fn remove_first_or_null(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    remove_first_impl(h, &a, true, true)
}

fn remove_last_or_null(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    remove_first_impl(h, &a, false, true)
}

fn sort(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let l = the_list(h, &a, "sort")?;
    let items = l.borrow().items.clone();
    let sorted = sort_by(h, items, &mut |h, x, y| h.compare(x, y))?;
    l.borrow_mut().items = sorted;
    Ok(Value::Unit)
}

fn sort_by_impl(h: &mut dyn Host, a: &Args<'_>, desc: bool) -> Res<Value> {
    let l = the_list(h, a, "sortBy")?;
    let f = need(h, a, 0, "sortBy")?.clone();
    let items = l.borrow().items.clone();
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
    l.borrow_mut().items = sorted.into_iter().filter_map(|p| if let Value::Pair(p) = p { Some(p.1.clone()) } else { None }).collect();
    Ok(Value::Unit)
}

fn sort_by_f(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    sort_by_impl(h, &a, false)
}

fn sort_by_descending(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    sort_by_impl(h, &a, true)
}

fn reverse(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    the_list(h, &a, "reverse")?.borrow_mut().items.reverse();
    Ok(Value::Unit)
}

/// `c += x`: `plusAssign(element)` or `plusAssign(elements)`.
fn plus_assign(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let x = a.arg(0);
    let multi = matches!(x, Value::List(_) | Value::Set(_) | Value::Seq(_) | Value::Range(_));
    if multi {
        let me = this(h, &a, "plusAssign")?.clone();
        let existing = elements(h, &me)?;
        if existing.iter().any(|e| matches!(e, Value::List(_) | Value::Set(_) | Value::Seq(_) | Value::Range(_))) {
            return Err(unsup(h, "plusAssign: an element or a collection of elements cannot be told apart"));
        }
        let items = elements(h, &x)?;
        match the_coll(h, &a, "plusAssign")? {
            Coll::List(l) => l.borrow_mut().items.extend(items),
            Coll::Set(s) => {
                for i in items {
                    set_add(h, &s, i)?;
                }
            }
        }
    } else {
        match the_coll(h, &a, "plusAssign")? {
            Coll::List(l) => l.borrow_mut().items.push(x),
            Coll::Set(s) => {
                set_add(h, &s, x)?;
            }
        }
    }
    Ok(Value::Unit)
}

fn minus_assign(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let c = the_coll(h, &a, "minusAssign")?;
    let x = a.arg(0);
    if matches!(x, Value::List(_) | Value::Set(_) | Value::Seq(_) | Value::Range(_)) {
        // `minusAssign(elements)` removes every occurrence; an element that is itself a collection
        // cannot be told apart from it unless the receiver holds no collections
        let me = this(h, &a, "minusAssign")?.clone();
        let existing = elements(h, &me)?;
        if existing.iter().any(|e| matches!(e, Value::List(_) | Value::Set(_) | Value::Seq(_) | Value::Range(_))) {
            return Err(unsup(h, "minusAssign: an element or a collection of elements cannot be told apart"));
        }
        let rem = elements(h, &x)?;
        filter_in_place(h, &c, &mut |h, e| {
            for y in &rem {
                if h.equals(e, y)? {
                    return Ok(false);
                }
            }
            Ok(true)
        })?;
        return Ok(Value::Unit);
    }
    remove_one(h, &c, &x)?;
    Ok(Value::Unit)
}

// --- the `...To(destination)` family -----------------------------------------------------------

/// Adds to a mutable list or set destination.
fn add_to(h: &mut dyn Host, dest: &Value, x: Value) -> Res<()> {
    match dest {
        Value::List(l) if !l.borrow().read_only => {
            l.borrow_mut().items.push(x);
            Ok(())
        }
        Value::Set(s) if !s.borrow().read_only => {
            set_add(h, s, x)?;
            Ok(())
        }
        Value::Null => Err(npe(h, "destination")),
        _ => Err(unsup(h, "the destination is not a mutable list or set")),
    }
}

fn dest_and_fn(h: &mut dyn Host, a: &Args<'_>, what: &str) -> Res<(Value, Value, Value)> {
    let r = this(h, a, what)?.clone();
    let dest = need(h, a, 0, what)?.clone();
    let f = match a.get(1) {
        Some(f @ Value::Fun(_)) => f.clone(),
        _ => return Err(unsup(h, format!("{what}: expected a lambda"))),
    };
    Ok((r, dest, f))
}

fn map_to(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let (r, dest, f) = dest_and_fn(h, &a, "mapTo")?;
    let mut it = iter(h, &r)?;
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        let v = h.invoke(&f, &[x])?;
        add_to(h, &dest, v)?;
    }
    Ok(dest)
}

fn map_not_null_to(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let (r, dest, f) = dest_and_fn(h, &a, "mapNotNullTo")?;
    let mut it = iter(h, &r)?;
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        let v = h.invoke(&f, &[x])?;
        if !v.is_null() {
            add_to(h, &dest, v)?;
        }
    }
    Ok(dest)
}

fn flat_map_to(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let (r, dest, f) = dest_and_fn(h, &a, "flatMapTo")?;
    let mut it = iter(h, &r)?;
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        let v = h.invoke(&f, &[x])?;
        for y in elements(h, &v)? {
            add_to(h, &dest, y)?;
        }
    }
    Ok(dest)
}

fn filter_to_impl(h: &mut dyn Host, a: &Args<'_>, what: &str, keep: bool) -> Res<Value> {
    let (r, dest, f) = dest_and_fn(h, a, what)?;
    let mut it = iter(h, &r)?;
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        if truthy(h, &f, x.clone())? == keep {
            add_to(h, &dest, x)?;
        }
    }
    Ok(dest)
}

fn filter_to(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    filter_to_impl(h, &a, "filterTo", true)
}

fn filter_not_to(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    filter_to_impl(h, &a, "filterNotTo", false)
}

/// `List.asReversed()`: a reversed view in Kotlin; here a read-only snapshot (a later change to the
/// source list is not seen).
fn as_reversed(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = this(h, &a, "asReversed")?.clone();
    let mut items = elements(h, &r)?;
    items.reverse();
    Ok(Value::list(items))
}

// --- constructors ------------------------------------------------------------------------------

fn args_vec(a: &Args<'_>) -> Vec<Value> {
    a.args.iter().map(|x| x.clone().unwrap_or(Value::Null)).collect()
}

fn list_of(_h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    Ok(Value::list(args_vec(&a)))
}

fn mutable_list_of(_h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    Ok(Value::mutable_list(args_vec(&a)))
}

fn list_of_not_null(_h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    Ok(Value::list(args_vec(&a).into_iter().filter(|v| !v.is_null()).collect()))
}

fn set_of_not_null(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let kept: Vec<Value> = args_vec(&a).into_iter().filter(|v| !v.is_null()).collect();
    new_set(h, kept, true)
}

fn set_of(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    new_set(h, args_vec(&a), true)
}

fn mutable_set_of(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    new_set(h, args_vec(&a), false)
}

fn array_list_ctor(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    match a.get(0) {
        None => Ok(Value::mutable_list(vec![])),
        Some(Value::Int(n)) => {
            if *n < 0 {
                return Err(exc(h, "IllegalArgumentException", format!("Illegal Capacity: {n}")));
            }
            Ok(Value::mutable_list(vec![]))
        }
        Some(c) => Ok(Value::mutable_list(elements(h, &c.clone())?)),
    }
}

fn linked_set_ctor(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    match a.get(0) {
        None | Some(Value::Int(_)) => new_set(h, vec![], false),
        Some(c) => {
            let items = elements(h, &c.clone())?;
            new_set(h, items, false)
        }
    }
}

fn list_ctor(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let n = int(h, need(h, &a, 0, "List")?, "List")?;
    let f = need(h, &a, 1, "List")?.clone();
    if n < 0 {
        return Err(exc(h, "IllegalArgumentException", format!("Illegal Capacity: {n}")));
    }
    if n as u32 > h.budgets().size {
        return Err(size_stop(h));
    }
    let mut out = Vec::with_capacity(n as usize);
    for i in 0..n {
        h.tick(1)?;
        out.push(h.invoke(&f, &[Value::Int(i)])?);
    }
    Ok(Value::list(out))
}

fn array_of(_h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    Ok(Value::mutable_list(args_vec(&a)))
}

fn build_list(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let f = need(h, &a, a.args.len().saturating_sub(1), "buildList")?.clone();
    let l = Value::mutable_list(vec![]);
    h.invoke_with_receiver(&f, l.clone(), &[])?;
    if let Value::List(r) = &l {
        r.borrow_mut().read_only = true;
    }
    Ok(l)
}

fn build_set(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let f = need(h, &a, a.args.len().saturating_sub(1), "buildSet")?.clone();
    let s = new_set(h, vec![], false)?;
    h.invoke_with_receiver(&f, s.clone(), &[])?;
    if let Value::Set(r) = &s {
        r.borrow_mut().read_only = true;
    }
    Ok(s)
}

fn never(h: &mut dyn Host, _a: Args<'_>) -> Res<Value> {
    Err(unsup(h, "hash-ordered collections are refused"))
}

pub fn register(t: &mut Table) {
    mem(MC, "add", 1, 2, add).d("add(e) or add(index, e)").add(t);
    mem(MC, "addAll", 1, 2, add_all).d("returns whether the collection changed").add(t);
    mem(MC, "remove", 1, 1, remove).add(t);
    mem(ML, "removeAt", 1, 1, remove_at).add(t);
    ext(MC, "removeAll", 1, 1, remove_all).inl().d("a collection or a predicate").add(t);
    mem(MC, "retainAll", 1, 1, retain_all).inl().add(t);
    mem(MC, "removeIf", 1, 1, remove_if).inl().add(t);
    mem(&[B::MutableList, B::MutableSet, B::MutableMap], "clear", 0, 0, clear).add(t);
    mem(ML, "set", 2, 2, set).add(t);
    ext(ML, "removeFirst", 0, 0, remove_first).add(t);
    ext(ML, "removeLast", 0, 0, remove_last).add(t);
    ext(ML, "removeFirstOrNull", 0, 0, remove_first_or_null).add(t);
    ext(ML, "removeLastOrNull", 0, 0, remove_last_or_null).add(t);
    ext(ML, "sort", 0, 0, sort).add(t);
    ext(ML, "sortBy", 1, 1, sort_by_f).inl().add(t);
    ext(ML, "sortByDescending", 1, 1, sort_by_descending).inl().add(t);
    ext(ML, "reverse", 0, 0, reverse).add(t);
    ext(MC, "plusAssign", 1, 1, plus_assign).add(t);
    ext(MC, "minusAssign", 1, 1, minus_assign).add(t);

    let all4 = &[B::Iterable, B::Sequence, B::CharSequence, B::Map];
    let is = &[B::Iterable, B::Sequence];
    ext(all4, "mapTo", 2, 2, map_to).inl().d("the destination is a mutable list or set").add(t);
    ext(all4, "mapNotNullTo", 2, 2, map_not_null_to).inl().add(t);
    ext(all4, "flatMapTo", 2, 2, flat_map_to).inl().add(t);
    ext(is, "filterTo", 2, 2, filter_to).inl().add(t);
    ext(is, "filterNotTo", 2, 2, filter_not_to).inl().add(t);
    ext(&[B::List], "asReversed", 0, 0, as_reversed).d("a read-only snapshot, not a live view").add(t);

    top(COLLECTIONS, "listOf", 0, u8::MAX, list_of).d("a read-only list").add(t);
    top(COLLECTIONS, "emptyList", 0, 0, list_of).add(t);
    top(COLLECTIONS, "listOfNotNull", 1, u8::MAX, list_of_not_null).add(t);
    top(COLLECTIONS, "setOfNotNull", 1, u8::MAX, set_of_not_null).d("insertion ordered (LinkedHashSet)").add(t);
    top(COLLECTIONS, "mutableListOf", 0, u8::MAX, mutable_list_of).add(t);
    top(COLLECTIONS, "arrayListOf", 0, u8::MAX, mutable_list_of).add(t);
    top(COLLECTIONS, "setOf", 0, u8::MAX, set_of).d("insertion ordered (LinkedHashSet)").add(t);
    top(COLLECTIONS, "emptySet", 0, 0, set_of).add(t);
    top(COLLECTIONS, "mutableSetOf", 0, u8::MAX, mutable_set_of).add(t);
    top(COLLECTIONS, "linkedSetOf", 0, u8::MAX, mutable_set_of).add(t);
    ctor(COLLECTIONS, "ArrayList", 0, 1, array_list_ctor).add(t);
    ctor(COLLECTIONS, "LinkedHashSet", 0, 1, linked_set_ctor).add(t);
    ctor(COLLECTIONS, "List", 2, 2, list_ctor).inl().add(t);
    top("kotlin", "arrayOf", 0, u8::MAX, array_of).d("a fixed-size array is modelled as a mutable list").add(t);
    top(COLLECTIONS, "buildList", 1, 2, build_list).inl().add(t);
    top(COLLECTIONS, "buildSet", 1, 2, build_set).inl().add(t);
    for n in ["hashSetOf"] {
        top(COLLECTIONS, n, 0, u8::MAX, never).refused(RefusalKind::HashOrder).add(t);
    }
    ctor(COLLECTIONS, "HashSet", 0, 1, never).refused(RefusalKind::HashOrder).add(t);
    let _ = (MapVal::default, MS);
}
