//! `Map` / `MutableMap` members and the map constructors. A map is a `LinkedHashMap`: insertion
//! ordered. `keys` and `values` are snapshots (a mutation through them is not modelled);
//! `entries` is a list of `Map.Entry` values.

use super::util::*;
use super::{ctor, entry, ext, mem, prop, top, COLLECTIONS, EntryVal};
use crate::rulesrc::allow::{Args, BuiltinClass as B, Host, Table};
use crate::rulesrc::spec::RefusalKind;
use crate::rulesrc::value::{MapVal, Res, Value};
use std::cell::RefCell;
use std::rc::Rc;

const MAP: &[B] = &[B::Map];
const MM: &[B] = &[B::MutableMap];

fn the_map(h: &dyn Host, a: &Args<'_>, what: &str) -> Res<Rc<RefCell<MapVal>>> {
    match this(h, a, what)? {
        Value::Map(m) => Ok(m.clone()),
        _ => Err(unsup(h, format!("{what}: expected a Map"))),
    }
}

fn writable(h: &dyn Host, a: &Args<'_>, what: &str) -> Res<Rc<RefCell<MapVal>>> {
    let m = the_map(h, a, what)?;
    if m.borrow().read_only {
        return Err(exc(h, "UnsupportedOperationException", "the map is read-only"));
    }
    Ok(m)
}

fn size(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    Ok(Value::Int(the_map(h, &a, "size")?.borrow().keys.len() as i32))
}

fn is_empty(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    Ok(Value::Bool(the_map(h, &a, "isEmpty")?.borrow().keys.is_empty()))
}

fn is_not_empty(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    Ok(Value::Bool(!the_map(h, &a, "isNotEmpty")?.borrow().keys.is_empty()))
}

fn contains_key(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let m = the_map(h, &a, "containsKey")?;
    Ok(Value::Bool(map_find(h, &m, &a.arg(0))?.is_some()))
}

fn contains_value(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let m = the_map(h, &a, "containsValue")?;
    let x = a.arg(0);
    let vals = m.borrow().values.clone();
    for v in vals {
        if h.equals(&v, &x)? {
            return Ok(Value::Bool(true));
        }
    }
    Ok(Value::Bool(false))
}

fn lookup(h: &mut dyn Host, m: &Rc<RefCell<MapVal>>, k: &Value) -> Res<Option<Value>> {
    Ok(map_find(h, m, k)?.map(|i| m.borrow().values[i].clone()))
}

fn get(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let m = the_map(h, &a, "get")?;
    Ok(lookup(h, &m, &a.arg(0))?.unwrap_or(Value::Null))
}

fn get_or_default(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let m = the_map(h, &a, "getOrDefault")?;
    Ok(lookup(h, &m, &a.arg(0))?.unwrap_or_else(|| a.arg(1)))
}

fn get_value(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let m = the_map(h, &a, "getValue")?;
    let k = a.arg(0);
    match lookup(h, &m, &k)? {
        Some(v) => Ok(v),
        None => {
            let ks = h.to_kstring(&k)?;
            Err(exc(h, "NoSuchElementException", format!("Key {} is missing in the map.", ks.to_string_lossy())))
        }
    }
}

fn get_or_else(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let m = the_map(h, &a, "getOrElse")?;
    let f = need(h, &a, 1, "getOrElse")?.clone();
    match lookup(h, &m, &a.arg(0))? {
        Some(v) => Ok(v),
        None => h.invoke(&f, &[]),
    }
}

fn get_or_put(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let m = writable(h, &a, "getOrPut")?;
    let k = a.arg(0);
    let f = need(h, &a, 1, "getOrPut")?.clone();
    match lookup(h, &m, &k)? {
        Some(v) if !v.is_null() => Ok(v),
        _ => {
            let v = h.invoke(&f, &[])?;
            map_put(h, &m, k, v.clone())?;
            Ok(v)
        }
    }
}

fn compute_if_absent(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let m = writable(h, &a, "computeIfAbsent")?;
    let k = a.arg(0);
    let f = need(h, &a, 1, "computeIfAbsent")?.clone();
    match lookup(h, &m, &k)? {
        Some(v) if !v.is_null() => Ok(v),
        _ => {
            let v = h.invoke(&f, &[k.clone()])?;
            if !v.is_null() {
                map_put(h, &m, k, v.clone())?;
            }
            Ok(v)
        }
    }
}

fn keys(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let m = the_map(h, &a, "keys")?;
    let ks = m.borrow().keys.clone();
    new_set(h, ks, true)
}

fn values(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    Ok(Value::list(the_map(h, &a, "values")?.borrow().values.clone()))
}

fn entries(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    Ok(Value::list(super::map_entries(&the_map(h, &a, "entries")?.borrow())))
}

fn put(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let m = writable(h, &a, "put")?;
    Ok(map_put(h, &m, a.arg(0), a.arg(1))?.unwrap_or(Value::Null))
}

fn set(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    put(h, a)?;
    Ok(Value::Unit)
}

fn pairs_of(h: &mut dyn Host, v: &Value) -> Res<Vec<(Value, Value)>> {
    match v {
        Value::Map(m) => {
            let m = m.borrow();
            Ok(m.keys.iter().cloned().zip(m.values.iter().cloned()).collect())
        }
        Value::Pair(p) => Ok(vec![(p.0.clone(), p.1.clone())]),
        Value::List(_) | Value::Set(_) | Value::Seq(_) => {
            let mut out = Vec::new();
            for x in elements(h, v)? {
                match x {
                    Value::Pair(p) => out.push((p.0.clone(), p.1.clone())),
                    _ => return Err(unsup(h, "expected pairs")),
                }
            }
            Ok(out)
        }
        Value::Host(o) => match o.as_any().downcast_ref::<EntryVal>() {
            Some(e) => Ok(vec![(e.key.clone(), e.value.clone())]),
            None => Err(unsup(h, "expected a Pair or a Map")),
        },
        _ => Err(unsup(h, "expected a Pair or a Map")),
    }
}

fn put_all(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let m = writable(h, &a, "putAll")?;
    for (k, v) in pairs_of(h, &a.arg(0))? {
        map_put(h, &m, k, v)?;
    }
    Ok(Value::Unit)
}

fn remove(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let m = writable(h, &a, "remove")?;
    Ok(match map_find(h, &m, &a.arg(0))? {
        Some(i) => map_remove_at(&m, i).1,
        None => Value::Null,
    })
}

fn plus(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let m = the_map(h, &a, "plus")?;
    let mut ps: Vec<(Value, Value)> = {
        let m = m.borrow();
        m.keys.iter().cloned().zip(m.values.iter().cloned()).collect()
    };
    ps.extend(pairs_of(h, &a.arg(0))?);
    new_map(h, ps, true)
}

fn minus(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let m = the_map(h, &a, "minus")?;
    let ks = match a.arg(0) {
        l @ (Value::List(_) | Value::Set(_) | Value::Seq(_)) => elements(h, &l)?,
        k => vec![k],
    };
    let ps: Vec<(Value, Value)> = {
        let m = m.borrow();
        m.keys.iter().cloned().zip(m.values.iter().cloned()).collect()
    };
    let mut out = Vec::new();
    'o: for (k, v) in ps {
        for x in &ks {
            if h.equals(&k, x)? {
                continue 'o;
            }
        }
        out.push((k, v));
    }
    new_map(h, out, true)
}

fn plus_assign(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    put_all(h, a)
}

fn minus_assign(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let m = writable(h, &a, "minusAssign")?;
    let k = a.arg(0);
    if matches!(k, Value::List(_) | Value::Set(_) | Value::Seq(_)) {
        for x in elements(h, &k)? {
            if let Some(i) = map_find(h, &m, &x)? {
                map_remove_at(&m, i);
            }
        }
    } else if let Some(i) = map_find(h, &m, &k)? {
        map_remove_at(&m, i);
    }
    Ok(Value::Unit)
}

fn snapshot(m: &Rc<RefCell<MapVal>>) -> Vec<(Value, Value)> {
    let m = m.borrow();
    m.keys.iter().cloned().zip(m.values.iter().cloned()).collect()
}

fn filter(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let m = the_map(h, &a, "filter")?;
    let f = need(h, &a, 0, "filter")?.clone();
    let mut out = Vec::new();
    for (k, v) in snapshot(&m) {
        h.tick(1)?;
        if truthy(h, &f, entry(k.clone(), v.clone()))? {
            out.push((k, v));
        }
    }
    new_map(h, out, true)
}

fn filter_keys(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let m = the_map(h, &a, "filterKeys")?;
    let f = need(h, &a, 0, "filterKeys")?.clone();
    let mut out = Vec::new();
    for (k, v) in snapshot(&m) {
        h.tick(1)?;
        if truthy(h, &f, k.clone())? {
            out.push((k, v));
        }
    }
    new_map(h, out, true)
}

fn filter_values(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let m = the_map(h, &a, "filterValues")?;
    let f = need(h, &a, 0, "filterValues")?.clone();
    let mut out = Vec::new();
    for (k, v) in snapshot(&m) {
        h.tick(1)?;
        if truthy(h, &f, v.clone())? {
            out.push((k, v));
        }
    }
    new_map(h, out, true)
}

fn map_values(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let m = the_map(h, &a, "mapValues")?;
    let f = need(h, &a, 0, "mapValues")?.clone();
    let mut out = Vec::new();
    for (k, v) in snapshot(&m) {
        h.tick(1)?;
        let nv = h.invoke(&f, &[entry(k.clone(), v)])?;
        out.push((k, nv));
    }
    new_map(h, out, true)
}

fn map_keys(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let m = the_map(h, &a, "mapKeys")?;
    let f = need(h, &a, 0, "mapKeys")?.clone();
    let mut out = Vec::new();
    for (k, v) in snapshot(&m) {
        h.tick(1)?;
        let nk = h.invoke(&f, &[entry(k, v.clone())])?;
        out.push((nk, v));
    }
    new_map(h, out, true)
}

/// `groupingBy { key }`: the source and the key selector; the selector runs in `eachCount()`.
pub struct GroupingVal {
    pub source: Value,
    pub key: Value,
}

impl crate::rulesrc::value::HostValue for GroupingVal {
    fn class(&self) -> crate::rulesrc::ir::ClassRef {
        crate::rulesrc::ir::ClassRef::Builtin(B::Grouping)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

fn grouping_by(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let source = this(h, &a, "groupingBy")?.clone();
    let key = match a.get(0) {
        Some(f @ Value::Fun(_)) => f.clone(),
        _ => return Err(unsup(h, "groupingBy: expected a lambda")),
    };
    Ok(Value::Host(Rc::new(GroupingVal { source, key })))
}

fn each_count(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let g = match this(h, &a, "eachCount")? {
        Value::Host(o) => match o.as_any().downcast_ref::<GroupingVal>() {
            Some(g) => (g.source.clone(), g.key.clone()),
            None => return Err(unsup(h, "eachCount: expected a Grouping")),
        },
        _ => return Err(unsup(h, "eachCount: expected a Grouping")),
    };
    let m = match new_map(h, vec![], false)? {
        Value::Map(m) => m,
        _ => unreachable!(),
    };
    let mut it = iter(h, &g.0)?;
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        let k = h.invoke(&g.1, &[x])?;
        match map_find(h, &m, &k)? {
            Some(i) => {
                let n = if let Value::Int(n) = &m.borrow().values[i] { *n } else { 0 };
                m.borrow_mut().values[i] = Value::Int(n + 1);
            }
            None => {
                map_put(h, &m, k, Value::Int(1))?;
            }
        }
    }
    // `Map<K, Int>`: read-only to Kotlin.
    m.borrow_mut().read_only = true;
    Ok(Value::Map(m))
}

fn to_map(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let m = the_map(h, &a, "toMap")?;
    new_map(h, snapshot(&m), true)
}

fn to_mutable_map(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let m = the_map(h, &a, "toMutableMap")?;
    new_map(h, snapshot(&m), false)
}

fn to_list(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let m = the_map(h, &a, "toList")?;
    Ok(Value::list(snapshot(&m).into_iter().map(|(k, v)| Value::Pair(Rc::new((k, v)))).collect()))
}

fn map_of(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let mut ps = Vec::new();
    for x in a.args.iter().flatten() {
        match x {
            Value::Pair(p) => ps.push((p.0.clone(), p.1.clone())),
            _ => return Err(unsup(h, "mapOf: expected pairs")),
        }
    }
    new_map(h, ps, true)
}

fn mutable_map_of(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let m = map_of(h, a)?;
    if let Value::Map(r) = &m {
        r.borrow_mut().read_only = false;
    }
    Ok(m)
}

fn linked_map_ctor(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    match a.get(0) {
        None | Some(Value::Int(_)) => new_map(h, vec![], false),
        Some(Value::Map(m)) => {
            let ps = snapshot(m);
            new_map(h, ps, false)
        }
        _ => Err(unsup(h, "LinkedHashMap: unexpected argument")),
    }
}

fn build_map(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let f = need(h, &a, a.args.len().saturating_sub(1), "buildMap")?.clone();
    let m = new_map(h, vec![], false)?;
    h.invoke_with_receiver(&f, m.clone(), &[])?;
    if let Value::Map(r) = &m {
        r.borrow_mut().read_only = true;
    }
    Ok(m)
}

fn never(h: &mut dyn Host, _a: Args<'_>) -> Res<Value> {
    Err(unsup(h, "hash-ordered collections are refused"))
}

fn for_each(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let m = the_map(h, &a, "forEach")?;
    let f = need(h, &a, 0, "forEach")?.clone();
    // `{ k, v -> }`: Java's `Map.forEach(BiConsumer)`, the same order (a `LinkedHashMap`'s).
    let pair = h.fun_params(&f) == Some(2);
    for (k, v) in snapshot(&m) {
        h.tick(1)?;
        if pair {
            h.invoke(&f, &[k, v])?;
        } else {
            h.invoke(&f, &[entry(k, v)])?;
        }
    }
    Ok(Value::Unit)
}

pub fn register(t: &mut Table) {
    prop(MAP, "size", size).add(t);
    mem(MAP, "isEmpty", 0, 0, is_empty).add(t);
    ext(MAP, "isNotEmpty", 0, 0, is_not_empty).add(t);
    mem(MAP, "containsKey", 1, 1, contains_key).add(t);
    mem(MAP, "contains", 1, 1, contains_key).d("`key in map`").add(t);
    mem(MAP, "containsValue", 1, 1, contains_value).add(t);
    mem(MAP, "get", 1, 1, get).add(t);
    mem(MAP, "getOrDefault", 2, 2, get_or_default).add(t);
    ext(MAP, "getValue", 1, 1, get_value).d("NoSuchElementException").add(t);
    ext(MAP, "getOrElse", 2, 2, get_or_else).inl().add(t);
    ext(MM, "getOrPut", 2, 2, get_or_put).inl().d("a null value counts as missing").add(t);
    mem(MM, "computeIfAbsent", 2, 2, compute_if_absent).inl().add(t);
    prop(MAP, "keys", keys).d("a snapshot").add(t);
    prop(MAP, "values", values).d("a snapshot").add(t);
    prop(MAP, "entries", entries).d("a list of entries").add(t);
    mem(MM, "put", 2, 2, put).add(t);
    ext(MM, "set", 2, 2, set).add(t);
    mem(MM, "putAll", 1, 1, put_all).add(t);
    mem(MM, "remove", 1, 1, remove).add(t);
    ext(MAP, "plus", 1, 1, plus).d("a Pair, a Map, or pairs").add(t);
    ext(MAP, "minus", 1, 1, minus).add(t);
    ext(MM, "plusAssign", 1, 1, plus_assign).add(t);
    ext(MM, "minusAssign", 1, 1, minus_assign).add(t);
    ext(MAP, "filter", 1, 1, filter).inl().add(t);
    ext(MAP, "filterKeys", 1, 1, filter_keys).inl().add(t);
    ext(MAP, "filterValues", 1, 1, filter_values).inl().add(t);
    ext(MAP, "mapValues", 1, 1, map_values).inl().add(t);
    ext(MAP, "mapKeys", 1, 1, map_keys).inl().add(t);
    ext(MAP, "toMap", 0, 0, to_map).add(t);
    ext(MAP, "toMutableMap", 0, 0, to_mutable_map).add(t);
    ext(MAP, "toList", 0, 0, to_list).add(t);
    ext(MAP, "forEach", 1, 1, for_each).inl().d("the lambda gets one Map.Entry; a two-parameter lambda is Java's forEach(BiConsumer): key, value (lang conformance collections)").add(t);
    ext(&[B::Iterable, B::Sequence, B::CharSequence], "groupingBy", 1, 1, grouping_by).inl().d("only `eachCount()` is modelled").add(t);
    ext(&[B::Grouping], "eachCount", 0, 0, each_count).add(t);
    top(COLLECTIONS, "mapOf", 0, u8::MAX, map_of).d("insertion ordered (LinkedHashMap)").add(t);
    top(COLLECTIONS, "emptyMap", 0, 0, map_of).add(t);
    top(COLLECTIONS, "mutableMapOf", 0, u8::MAX, mutable_map_of).add(t);
    top(COLLECTIONS, "linkedMapOf", 0, u8::MAX, mutable_map_of).add(t);
    ctor(COLLECTIONS, "LinkedHashMap", 0, 1, linked_map_ctor).add(t);
    top(COLLECTIONS, "buildMap", 1, 2, build_map).inl().add(t);
    top(COLLECTIONS, "hashMapOf", 0, u8::MAX, never).refused(RefusalKind::HashOrder).add(t);
    ctor(COLLECTIONS, "HashMap", 0, 1, never).refused(RefusalKind::HashOrder).add(t);
}
