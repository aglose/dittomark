//! Helpers shared by the stdlib rows: argument access, stops, iteration over every iterable
//! value (lists, sets, ranges, lazy sequences, strings, maps), hashed set / map access through
//! the host's `equals` / `hash`, and a stable sort with a fallible comparison.

use crate::rulesrc::allow::BuiltinClass;
use crate::rulesrc::allow::{Args, Host};
use crate::rulesrc::ir::{ClassRef, Ty};
use crate::rulesrc::spec::{Budget, Stop, StopKind};
use crate::rulesrc::value::{IntRange, KStr, ListVal, MapVal, Res, SeqOp, SeqSource, SeqVal, SetVal, Unwind, Value};
use std::cell::RefCell;
use std::cmp::Ordering;
use std::rc::Rc;

pub type R = Res<Value>;

/// The stop the JVM's exception would be.
pub fn exc(h: &dyn Host, name: &'static str, detail: impl Into<String>) -> Unwind {
    h.stop(Stop::exception(name, detail))
}

/// A stop where a row met a value it has no exact answer for.
pub fn unsup(h: &dyn Host, detail: impl Into<String>) -> Unwind {
    h.stop(Stop::unsupported(detail))
}

pub fn npe(h: &dyn Host, what: &str) -> Unwind {
    exc(h, "NullPointerException", format!("null receiver of {what}"))
}

pub fn size_stop(h: &dyn Host) -> Unwind {
    h.stop(Stop::new(StopKind::Budget(Budget::Size), "collection too large"))
}

/// A string argument or receiver value (a `String` or a `StringBuilder`).
pub fn kstr(h: &dyn Host, v: &Value, what: &str) -> Res<KStr> {
    match v {
        Value::Str(s) => Ok(s.clone()),
        Value::Host(o) if o.class() == ClassRef::Builtin(BuiltinClass::StringBuilder) => match o.to_kstring() {
            Some(s) => Ok(s),
            None => Err(unsup(h, format!("{what}: StringBuilder"))),
        },
        Value::Null => Err(npe(h, what)),
        _ => Err(unsup(h, format!("{what}: expected a String"))),
    }
}

pub fn int(h: &dyn Host, v: &Value, what: &str) -> Res<i32> {
    match v {
        Value::Int(i) => Ok(*i),
        Value::Null => Err(npe(h, what)),
        _ => Err(unsup(h, format!("{what}: expected an Int"))),
    }
}

pub fn boolean(h: &dyn Host, v: &Value, what: &str) -> Res<bool> {
    match v {
        Value::Bool(b) => Ok(*b),
        Value::Null => Err(npe(h, what)),
        _ => Err(unsup(h, format!("{what}: expected a Boolean"))),
    }
}

pub fn chr(h: &dyn Host, v: &Value, what: &str) -> Res<u16> {
    match v {
        Value::Char(c) => Ok(*c),
        Value::Null => Err(npe(h, what)),
        _ => Err(unsup(h, format!("{what}: expected a Char"))),
    }
}

/// The receiver, or the NPE of calling a member on null.
pub fn this<'a>(h: &dyn Host, a: &'a Args<'_>, what: &str) -> Res<&'a Value> {
    match a.recv.as_ref() {
        Some(Value::Null) | None => Err(npe(h, what)),
        Some(v) => Ok(v),
    }
}

/// Argument `i` that must be present (not defaulted, not null).
pub fn need<'a>(h: &dyn Host, a: &'a Args<'_>, i: usize, what: &str) -> Res<&'a Value> {
    match a.get(i) {
        Some(Value::Null) => Err(npe(h, what)),
        Some(v) => Ok(v),
        None => Err(unsup(h, format!("{what}: missing argument {i}"))),
    }
}

/// A `Boolean` argument that defaults to `d` when left out.
pub fn flag(h: &dyn Host, a: &Args<'_>, i: usize, d: bool, what: &str) -> Res<bool> {
    match a.get(i) {
        None => Ok(d),
        Some(v) => boolean(h, v, what),
    }
}

pub fn opt_int(h: &dyn Host, a: &Args<'_>, i: usize, d: i32, what: &str) -> Res<i32> {
    match a.get(i) {
        None => Ok(d),
        Some(v) => int(h, v, what),
    }
}

pub fn s(v: &str) -> Value {
    Value::Str(KStr::new(v))
}

pub fn ks(v: KStr) -> Value {
    Value::Str(v)
}

/// A `Char` as a one-unit string.
pub fn unit_str(u: u16) -> KStr {
    KStr::from_units(&[u])
}

/// Number of elements of an `IntProgression`.
pub fn range_len(r: &IntRange) -> u64 {
    let (f, l, st) = (r.first as i64, r.last as i64, r.step as i64);
    if st > 0 {
        if f > l {
            0
        } else {
            ((l - f) / st) as u64 + 1
        }
    } else if f < l {
        0
    } else {
        ((f - l) / (-st)) as u64 + 1
    }
}

// --- iteration ---------------------------------------------------------------------------------

/// A pull iterator over any iterable value. Lists and sets are read live (a change in their
/// size during iteration stops the rule: the JVM's `ConcurrentModificationException`, or the
/// quirks around it), ranges are computed, lazy sequences evaluate their operations element by
/// element.
pub enum It {
    List { rc: Rc<RefCell<ListVal>>, i: usize, len0: usize },
    Set { rc: Rc<RefCell<SetVal>>, i: usize, len0: usize },
    Map { rc: Rc<RefCell<MapVal>>, i: usize, len0: usize },
    Range { cur: i64, left: u64, step: i64 },
    Chars { u: Vec<u16>, i: usize },
    Vec { v: Vec<Value>, i: usize },
    Seq(Box<SeqIter>),
}

pub fn iter(h: &mut dyn Host, v: &Value) -> Res<It> {
    Ok(match v {
        Value::List(l) => It::List { rc: l.clone(), i: 0, len0: l.borrow().items.len() },
        Value::Set(x) => It::Set { rc: x.clone(), i: 0, len0: x.borrow().items.len() },
        Value::Map(m) => It::Map { rc: m.clone(), i: 0, len0: m.borrow().keys.len() },
        Value::Range(r) => It::Range { cur: r.first as i64, left: range_len(r), step: r.step as i64 },
        Value::Str(k) => It::Chars { u: k.units().into_owned(), i: 0 },
        Value::Seq(sq) => It::Seq(Box::new(SeqIter::new(h, sq)?)),
        Value::Host(o) if o.class() == ClassRef::Builtin(BuiltinClass::StringBuilder) => match o.to_kstring() {
            Some(k) => It::Chars { u: k.units().into_owned(), i: 0 },
            None => return Err(unsup(h, "StringBuilder")),
        },
        Value::Null => return Err(npe(h, "iteration")),
        _ => return Err(unsup(h, "not an iterable value")),
    })
}

fn cme(h: &dyn Host) -> Unwind {
    exc(h, "ConcurrentModificationException", "the collection changed size while it was iterated")
}

impl It {
    pub fn next(&mut self, h: &mut dyn Host) -> Res<Option<Value>> {
        match self {
            It::List { rc, i, len0 } => {
                // ArrayList.Itr: `hasNext` is `cursor != size`, then `next` checks the modification count
                // (modelled by the size: an add and a remove inside one step go unnoticed)
                let l = rc.borrow();
                if *i == l.items.len() {
                    return Ok(None);
                }
                if l.items.len() != *len0 {
                    return Err(cme(h));
                }
                let r = l.items.get(*i).cloned();
                *i += 1;
                Ok(r)
            }
            It::Set { rc, i, len0 } => {
                // LinkedHashMap's iterators cache the next node: `hasNext` is decided when the previous
                // element was returned, so a change during the last step ends the loop silently
                let l = rc.borrow();
                if *i >= *len0 {
                    return Ok(None);
                }
                if l.items.len() != *len0 {
                    return Err(cme(h));
                }
                let r = l.items.get(*i).cloned();
                *i += 1;
                Ok(r)
            }
            It::Map { rc, i, len0 } => {
                let m = rc.borrow();
                if *i >= *len0 {
                    return Ok(None);
                }
                if m.keys.len() != *len0 {
                    return Err(cme(h));
                }
                if *i < m.keys.len() {
                    let e = super::entry(m.keys[*i].clone(), m.values[*i].clone());
                    *i += 1;
                    Ok(Some(e))
                } else {
                    Ok(None)
                }
            }
            It::Range { cur, left, step } => {
                if *left == 0 {
                    return Ok(None);
                }
                let v = *cur as i32;
                *left -= 1;
                *cur += *step;
                Ok(Some(Value::Int(v)))
            }
            It::Chars { u, i } => {
                let r = u.get(*i).map(|&c| Value::Char(c));
                if r.is_some() {
                    *i += 1;
                }
                Ok(r)
            }
            It::Vec { v, i } => {
                let r = v.get(*i).cloned();
                if r.is_some() {
                    *i += 1;
                }
                Ok(r)
            }
            It::Seq(sq) => sq.next(h),
        }
    }
}

/// Every element of an iterable value, in order. Stops with a size budget when it would be huge.
pub fn elements(h: &mut dyn Host, v: &Value) -> Res<Vec<Value>> {
    match v {
        Value::List(l) => return Ok(l.borrow().items.clone()),
        Value::Set(x) => return Ok(x.borrow().items.clone()),
        _ => {}
    }
    let mut it = iter(h, v)?;
    collect(h, &mut it)
}

pub fn collect(h: &mut dyn Host, it: &mut It) -> Res<Vec<Value>> {
    let max = h.budgets().size as usize;
    let mut out = Vec::new();
    while let Some(x) = it.next(h)? {
        h.tick(1)?;
        if out.len() >= max {
            return Err(size_stop(h));
        }
        out.push(x);
    }
    Ok(out)
}

// --- lazy sequences ----------------------------------------------------------------------------

fn clone_op(o: &SeqOp) -> SeqOp {
    match o {
        SeqOp::Map(f) => SeqOp::Map(f.clone()),
        SeqOp::MapNotNull(f) => SeqOp::MapNotNull(f.clone()),
        SeqOp::Filter(f) => SeqOp::Filter(f.clone()),
        SeqOp::FilterNot(f) => SeqOp::FilterNot(f.clone()),
        SeqOp::FilterIsInstance(t) => SeqOp::FilterIsInstance(*t),
        SeqOp::FlatMap(f) => SeqOp::FlatMap(f.clone()),
        SeqOp::TakeWhile(f) => SeqOp::TakeWhile(f.clone()),
        SeqOp::DropWhile(f) => SeqOp::DropWhile(f.clone()),
        SeqOp::Take(n) => SeqOp::Take(*n),
        SeqOp::Drop(n) => SeqOp::Drop(*n),
        SeqOp::WithIndex => SeqOp::WithIndex,
        SeqOp::Distinct => SeqOp::Distinct,
    }
}

fn clone_source(s: &SeqSource) -> SeqSource {
    match s {
        SeqSource::Of(v) => SeqSource::Of(v.clone()),
        SeqSource::Generate { seed, next } => SeqSource::Generate { seed: seed.clone(), next: next.clone() },
        SeqSource::Parents { from, with_self } => SeqSource::Parents { from: *from, with_self: *with_self },
        SeqSource::Values(v) => SeqSource::Values(v.clone()),
    }
}

/// A sequence with one more operation.
pub fn seq_with(sq: &SeqVal, op: SeqOp) -> Value {
    let mut ops: Vec<SeqOp> = sq.ops.iter().map(clone_op).collect();
    ops.push(op);
    Value::Seq(Rc::new(SeqVal { source: clone_source(&sq.source), ops }))
}

pub fn seq_of(items: Vec<Value>) -> Value {
    Value::Seq(Rc::new(SeqVal { source: SeqSource::Of(items), ops: Vec::new() }))
}

enum Src {
    Vec(Vec<Value>, usize),
    Generate { seed: Option<Value>, next: Value, cur: Option<Value>, started: bool },
    Parents { cur: Option<u32>, with_self: bool, started: bool },
}

enum St {
    None,
    Count(u32),
    Flag(bool),
    Buf(std::collections::VecDeque<Value>),
    Seen(Vec<Value>),
}

/// One pull-iteration over a `SeqVal`.
pub struct SeqIter {
    src: Src,
    ops: Vec<SeqOp>,
    st: Vec<St>,
}

impl SeqIter {
    pub fn new(h: &mut dyn Host, sq: &SeqVal) -> Res<SeqIter> {
        let src = match &sq.source {
            SeqSource::Of(v) | SeqSource::Values(v) => Src::Vec(v.clone(), 0),
            SeqSource::Generate { seed, next } => Src::Generate { seed: Some(seed.clone()), next: next.clone(), cur: None, started: false },
            SeqSource::Parents { from, with_self } => {
                if h.file().is_none() {
                    return Err(unsup(h, "parents outside a file"));
                }
                Src::Parents { cur: Some(*from), with_self: *with_self, started: false }
            }
        };
        let ops: Vec<SeqOp> = sq.ops.iter().map(clone_op).collect();
        let st = ops
            .iter()
            .map(|o| match o {
                SeqOp::Take(_) | SeqOp::Drop(_) | SeqOp::WithIndex => St::Count(0),
                SeqOp::DropWhile(_) => St::Flag(false),
                SeqOp::FlatMap(_) => St::Buf(Default::default()),
                SeqOp::Distinct => St::Seen(Vec::new()),
                _ => St::None,
            })
            .collect();
        Ok(SeqIter { src, ops, st })
    }

    pub fn next(&mut self, h: &mut dyn Host) -> Res<Option<Value>> {
        let n = self.ops.len();
        self.pull(h, n)
    }

    fn source_next(&mut self, h: &mut dyn Host) -> Res<Option<Value>> {
        match &mut self.src {
            Src::Vec(v, i) => {
                let r = v.get(*i).cloned();
                if r.is_some() {
                    *i += 1;
                }
                Ok(r)
            }
            Src::Generate { seed, next, cur, started } => {
                if !*started {
                    *started = true;
                    let first = match seed.take() {
                        Some(Value::Fun(f)) => h.invoke(&Value::Fun(f), &[])?,
                        Some(v) => v,
                        None => Value::Null,
                    };
                    *cur = if first.is_null() { None } else { Some(first) };
                    return Ok(cur.clone());
                }
                let Some(prev) = cur.clone() else { return Ok(None) };
                let nx = next.clone();
                let r = h.invoke(&nx, &[prev])?;
                *cur = if r.is_null() { None } else { Some(r) };
                Ok(cur.clone())
            }
            Src::Parents { cur, with_self, started } => {
                let Some(file) = h.file() else { return Ok(None) };
                let Some(c) = *cur else { return Ok(None) };
                if !*started {
                    *started = true;
                    if *with_self {
                        return Ok(Some(Value::Psi(c)));
                    }
                }
                let p = file.view.parent(c);
                *cur = p;
                Ok(p.map(Value::Psi))
            }
        }
    }

    /// The next element after the first `k` operations.
    fn pull(&mut self, h: &mut dyn Host, k: usize) -> Res<Option<Value>> {
        if k == 0 {
            return self.source_next(h);
        }
        let i = k - 1;
        h.tick(1)?;
        loop {
            // FlatMap drains its buffer first.
            if let (SeqOp::FlatMap(_), St::Buf(b)) = (&self.ops[i], &mut self.st[i]) {
                if let Some(x) = b.pop_front() {
                    return Ok(Some(x));
                }
            }
            if let (SeqOp::Take(n), St::Count(c)) = (&self.ops[i], &self.st[i]) {
                if *c >= *n {
                    return Ok(None);
                }
            }
            let Some(x) = self.pull(h, k - 1)? else { return Ok(None) };
            match &self.ops[i] {
                SeqOp::Map(f) => {
                    let f = f.clone();
                    return Ok(Some(h.invoke(&f, &[x])?));
                }
                SeqOp::MapNotNull(f) => {
                    let f = f.clone();
                    let r = h.invoke(&f, &[x])?;
                    if !r.is_null() {
                        return Ok(Some(r));
                    }
                }
                SeqOp::Filter(f) => {
                    let f = f.clone();
                    if truthy(h, &f, x.clone())? {
                        return Ok(Some(x));
                    }
                }
                SeqOp::FilterNot(f) => {
                    let f = f.clone();
                    if !truthy(h, &f, x.clone())? {
                        return Ok(Some(x));
                    }
                }
                SeqOp::FilterIsInstance(t) => {
                    let t: Ty = *t;
                    if h.is_instance(&x, &t) {
                        return Ok(Some(x));
                    }
                }
                SeqOp::FlatMap(f) => {
                    let f = f.clone();
                    let r = h.invoke(&f, &[x])?;
                    let items = elements(h, &r)?;
                    if let St::Buf(b) = &mut self.st[i] {
                        b.extend(items);
                    }
                }
                SeqOp::TakeWhile(f) => {
                    let f = f.clone();
                    if truthy(h, &f, x.clone())? {
                        return Ok(Some(x));
                    }
                    // Done for good: no later pull may call upstream again.
                    self.ops[i] = SeqOp::Take(0);
                    self.st[i] = St::Count(0);
                    return Ok(None);
                }
                SeqOp::DropWhile(f) => {
                    let f = f.clone();
                    let dropping = matches!(self.st[i], St::Flag(false));
                    if !dropping {
                        return Ok(Some(x));
                    }
                    if !truthy(h, &f, x.clone())? {
                        self.st[i] = St::Flag(true);
                        return Ok(Some(x));
                    }
                }
                SeqOp::Take(_) => {
                    if let St::Count(c) = &mut self.st[i] {
                        *c += 1;
                    }
                    return Ok(Some(x));
                }
                SeqOp::Drop(n) => {
                    let n = *n;
                    if let St::Count(c) = &mut self.st[i] {
                        if *c < n {
                            *c += 1;
                            continue;
                        }
                    }
                    return Ok(Some(x));
                }
                SeqOp::WithIndex => {
                    let idx = if let St::Count(c) = &mut self.st[i] {
                        let v = *c;
                        *c += 1;
                        v
                    } else {
                        0
                    };
                    return Ok(Some(super::indexed(idx as i32, x)));
                }
                SeqOp::Distinct => {
                    let seen = match &self.st[i] {
                        St::Seen(v) => v.clone(),
                        _ => Vec::new(),
                    };
                    let mut dup = false;
                    for y in &seen {
                        if h.equals(y, &x)? {
                            dup = true;
                            break;
                        }
                    }
                    if !dup {
                        if let St::Seen(v) = &mut self.st[i] {
                            v.push(x.clone());
                        }
                        return Ok(Some(x));
                    }
                }
            }
        }
    }
}

// --- calling lambdas ---------------------------------------------------------------------------

/// Call a predicate lambda.
pub fn truthy(h: &mut dyn Host, f: &Value, x: Value) -> Res<bool> {
    match h.invoke(f, &[x])? {
        Value::Bool(b) => Ok(b),
        Value::Null => Err(npe(h, "predicate result")),
        _ => Err(unsup(h, "predicate did not return a Boolean")),
    }
}

pub fn truthy2(h: &mut dyn Host, f: &Value, x: Value, y: Value) -> Res<bool> {
    match h.invoke(f, &[x, y])? {
        Value::Bool(b) => Ok(b),
        _ => Err(unsup(h, "predicate did not return a Boolean")),
    }
}

// --- hashed sets and maps ----------------------------------------------------------------------

pub fn set_find(h: &mut dyn Host, set: &Rc<RefCell<SetVal>>, v: &Value) -> Res<Option<usize>> {
    let hv = h.hash(v)?;
    let cands: Vec<(usize, Value)> = {
        let s = set.borrow();
        s.hashes.iter().enumerate().filter(|(_, &x)| x == hv).map(|(i, _)| (i, s.items[i].clone())).collect()
    };
    for (i, it) in cands {
        if h.equals(&it, v)? {
            return Ok(Some(i));
        }
    }
    Ok(None)
}

/// Add to a set; whether it was new.
pub fn set_add(h: &mut dyn Host, set: &Rc<RefCell<SetVal>>, v: Value) -> Res<bool> {
    if set_find(h, set, &v)?.is_some() {
        return Ok(false);
    }
    let hv = h.hash(&v)?;
    let mut s = set.borrow_mut();
    s.items.push(v);
    s.hashes.push(hv);
    Ok(true)
}

pub fn new_set(h: &mut dyn Host, items: Vec<Value>, read_only: bool) -> Res<Value> {
    let set = Rc::new(RefCell::new(SetVal { read_only, ..Default::default() }));
    for x in items {
        set_add(h, &set, x)?;
    }
    Ok(Value::Set(set))
}

pub fn map_find(h: &mut dyn Host, m: &Rc<RefCell<MapVal>>, k: &Value) -> Res<Option<usize>> {
    let hv = h.hash(k)?;
    let cands: Vec<(usize, Value)> = {
        let s = m.borrow();
        s.hashes.iter().enumerate().filter(|(_, &x)| x == hv).map(|(i, _)| (i, s.keys[i].clone())).collect()
    };
    for (i, it) in cands {
        if h.equals(&it, k)? {
            return Ok(Some(i));
        }
    }
    Ok(None)
}

/// `map[k] = v`; the previous value if any.
pub fn map_put(h: &mut dyn Host, m: &Rc<RefCell<MapVal>>, k: Value, v: Value) -> Res<Option<Value>> {
    if let Some(i) = map_find(h, m, &k)? {
        return Ok(Some(std::mem::replace(&mut m.borrow_mut().values[i], v)));
    }
    let hv = h.hash(&k)?;
    let mut s = m.borrow_mut();
    s.keys.push(k);
    s.values.push(v);
    s.hashes.push(hv);
    Ok(None)
}

pub fn new_map(h: &mut dyn Host, pairs: Vec<(Value, Value)>, read_only: bool) -> Res<Value> {
    let m = Rc::new(RefCell::new(MapVal { read_only, ..Default::default() }));
    for (k, v) in pairs {
        map_put(h, &m, k, v)?;
    }
    Ok(Value::Map(m))
}

pub fn map_remove_at(m: &Rc<RefCell<MapVal>>, i: usize) -> (Value, Value) {
    let mut s = m.borrow_mut();
    s.hashes.remove(i);
    (s.keys.remove(i), s.values.remove(i))
}

// --- sorting -----------------------------------------------------------------------------------

/// A stable merge sort with a comparison that may fail or run rule code.
pub fn sort_by(h: &mut dyn Host, v: Vec<Value>, cmp: &mut dyn FnMut(&mut dyn Host, &Value, &Value) -> Res<Ordering>) -> Res<Vec<Value>> {
    if v.len() <= 1 {
        return Ok(v);
    }
    let mid = v.len() / 2;
    let mut right = v;
    let left = right.drain(..mid).collect::<Vec<_>>();
    let left = sort_by(h, left, cmp)?;
    let right = sort_by(h, right, cmp)?;
    let mut out = Vec::with_capacity(left.len() + right.len());
    let (mut i, mut j) = (0, 0);
    while i < left.len() && j < right.len() {
        h.tick(1)?;
        if cmp(h, &right[j], &left[i])? == Ordering::Less {
            out.push(right[j].clone());
            j += 1;
        } else {
            out.push(left[i].clone());
            i += 1;
        }
    }
    out.extend_from_slice(&left[i..]);
    out.extend_from_slice(&right[j..]);
    Ok(out)
}
