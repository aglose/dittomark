//! Scope functions (`let`, `also`, `apply`, `run`, `with`, `takeIf`, `takeUnless`, `repeat`),
//! `lazy`, the preconditions (`require`, `check`, `error`: a failing one stops the rule),
//! `Pair` / `Triple` / `to` and their components, `Map.Entry` and `IndexedValue` members.
//! Every function that calls a lambda is `inline`: a non-local `return` / `break` / `continue`
//! travels through it unchanged.

use super::util::*;
use super::{ctor, eprop, ext, mem, prop, top, EntryVal, IndexedVal, KOTLIN};
use crate::rulesrc::allow::{Args, BuiltinClass as B, Host, Table};
use crate::rulesrc::ir::ClassRef;
use crate::rulesrc::spec::RefusalKind;
use crate::rulesrc::value::{HostValue, Res, Value};
use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;

const ANY: &[B] = &[B::Any];

fn f_arg(h: &mut dyn Host, a: &Args<'_>, i: usize, what: &str) -> Res<Value> {
    match a.get(i) {
        Some(f @ Value::Fun(_)) => Ok(f.clone()),
        _ => Err(unsup(h, format!("{what}: expected a lambda"))),
    }
}

fn let_f(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let f = f_arg(h, &a, 0, "let")?;
    h.invoke(&f, &[a.this()])
}

fn also(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let f = f_arg(h, &a, 0, "also")?;
    let r = a.this();
    h.invoke(&f, &[r.clone()])?;
    Ok(r)
}

fn apply(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let f = f_arg(h, &a, 0, "apply")?;
    let r = a.this();
    h.invoke_with_receiver(&f, r.clone(), &[])?;
    Ok(r)
}

fn run_ext(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let f = f_arg(h, &a, 0, "run")?;
    h.invoke_with_receiver(&f, a.this(), &[])
}

fn run_top(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let f = f_arg(h, &a, 0, "run")?;
    h.invoke(&f, &[])
}

fn with(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let f = f_arg(h, &a, 1, "with")?;
    h.invoke_with_receiver(&f, a.arg(0), &[])
}

fn take_if(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let f = f_arg(h, &a, 0, "takeIf")?;
    let r = a.this();
    Ok(if truthy(h, &f, r.clone())? { r } else { Value::Null })
}

fn take_unless(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let f = f_arg(h, &a, 0, "takeUnless")?;
    let r = a.this();
    Ok(if !truthy(h, &f, r.clone())? { r } else { Value::Null })
}

fn repeat(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let n = int(h, need(h, &a, 0, "repeat")?, "repeat")?;
    let f = f_arg(h, &a, 1, "repeat")?;
    for i in 0..n.max(0) {
        h.tick(1)?;
        h.invoke(&f, &[Value::Int(i)])?;
    }
    Ok(Value::Unit)
}

// --- preconditions -------------------------------------------------------------------------------

fn message(h: &mut dyn Host, a: &Args<'_>, i: usize, default: &str) -> Res<String> {
    match a.get(i) {
        Some(f @ Value::Fun(_)) => {
            let v = h.invoke(f, &[])?;
            Ok(h.to_kstring(&v)?.to_string_lossy())
        }
        Some(v) => Ok(h.to_kstring(&v.clone())?.to_string_lossy()),
        None => Ok(default.to_string()),
    }
}

fn require(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    if boolean(h, need(h, &a, 0, "require")?, "require")? {
        return Ok(Value::Unit);
    }
    let m = message(h, &a, 1, "Failed requirement.")?;
    Err(exc(h, "IllegalArgumentException", m))
}

fn check(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    if boolean(h, need(h, &a, 0, "check")?, "check")? {
        return Ok(Value::Unit);
    }
    let m = message(h, &a, 1, "Check failed.")?;
    Err(exc(h, "IllegalStateException", m))
}

fn require_not_null(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let v = a.arg(0);
    if !v.is_null() {
        return Ok(v);
    }
    let m = message(h, &a, 1, "Required value was null.")?;
    Err(exc(h, "IllegalArgumentException", m))
}

fn check_not_null(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let v = a.arg(0);
    if !v.is_null() {
        return Ok(v);
    }
    let m = message(h, &a, 1, "Required value was null.")?;
    Err(exc(h, "IllegalStateException", m))
}

fn error(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let m = message(h, &a, 0, "")?;
    Err(exc(h, "IllegalStateException", m))
}

fn todo(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let m = match a.get(0) {
        Some(v) => format!("An operation is not implemented: {}", h.to_kstring(&v.clone())?.to_string_lossy()),
        None => "An operation is not implemented.".to_string(),
    };
    Err(exc(h, "NotImplementedError", m))
}

fn refused(h: &mut dyn Host, _a: Args<'_>) -> Res<Value> {
    Err(unsup(h, "refused"))
}

// --- lazy ---------------------------------------------------------------------------------------

/// A `Lazy<T>`: evaluated on first `value`.
pub struct LazyVal {
    f: Value,
    cell: RefCell<Option<Value>>,
}

impl HostValue for LazyVal {
    fn class(&self) -> ClassRef {
        ClassRef::Builtin(B::Lazy)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

fn lazy(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let f = f_arg(h, &a, a.args.len().saturating_sub(1), "lazy")?;
    Ok(Value::Host(Rc::new(LazyVal { f, cell: RefCell::new(None) })))
}

fn lazy_value(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let Value::Host(o) = this(h, &a, "value")? else { return Err(unsup(h, "value: not a Lazy")) };
    let Some(l) = o.as_any().downcast_ref::<LazyVal>() else { return Err(unsup(h, "value: not a Lazy")) };
    if let Some(v) = l.cell.borrow().clone() {
        return Ok(v);
    }
    let v = h.invoke(&l.f, &[])?;
    *l.cell.borrow_mut() = Some(v.clone());
    Ok(v)
}

// --- Pair, Triple, entries, indexed values ---------------------------------------------------------

fn pair_ctor(_h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    Ok(Value::Pair(Rc::new((a.arg(0), a.arg(1)))))
}

fn to(_h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    Ok(Value::Pair(Rc::new((a.this(), a.arg(0)))))
}

fn triple_ctor(_h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    Ok(Value::Triple(Rc::new((a.arg(0), a.arg(1), a.arg(2)))))
}

/// `first` / `second` / `third` / `component1..3` by `data` (0, 1, 2).
fn part(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let r = this(h, &a, "component")?;
    match (r, a.data) {
        (Value::Pair(p), 0) => Ok(p.0.clone()),
        (Value::Pair(p), 1) => Ok(p.1.clone()),
        (Value::Triple(p), 0) => Ok(p.0.clone()),
        (Value::Triple(p), 1) => Ok(p.1.clone()),
        (Value::Triple(p), 2) => Ok(p.2.clone()),
        (Value::Host(o), n) => {
            if let Some(e) = o.as_any().downcast_ref::<EntryVal>() {
                return Ok(if n == 0 { e.key.clone() } else { e.value.clone() });
            }
            if let Some(i) = o.as_any().downcast_ref::<IndexedVal>() {
                return Ok(if n == 0 { Value::Int(i.index) } else { i.value.clone() });
            }
            Err(unsup(h, "component: not a Pair, Triple or Entry"))
        }
        _ => Err(unsup(h, "component: not a Pair or Triple")),
    }
}

fn pair_to_list(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    match this(h, &a, "toList")? {
        Value::Pair(p) => Ok(Value::list(vec![p.0.clone(), p.1.clone()])),
        Value::Triple(p) => Ok(Value::list(vec![p.0.clone(), p.1.clone(), p.2.clone()])),
        _ => Err(unsup(h, "toList: not a Pair or Triple")),
    }
}

fn entry_member(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let Value::Host(o) = this(h, &a, "entry member")? else { return Err(unsup(h, "not a Map.Entry")) };
    let Some(e) = o.as_any().downcast_ref::<EntryVal>() else { return Err(unsup(h, "not a Map.Entry")) };
    Ok(if a.data == 0 { e.key.clone() } else { e.value.clone() })
}

fn indexed_member(h: &mut dyn Host, a: Args<'_>) -> Res<Value> {
    let Value::Host(o) = this(h, &a, "IndexedValue member")? else { return Err(unsup(h, "not an IndexedValue")) };
    let Some(e) = o.as_any().downcast_ref::<IndexedVal>() else { return Err(unsup(h, "not an IndexedValue")) };
    Ok(if a.data == 0 { Value::Int(e.index) } else { e.value.clone() })
}

pub fn register(t: &mut Table) {
    ext(ANY, "let", 1, 1, let_f).inl().add(t);
    ext(ANY, "also", 1, 1, also).inl().add(t);
    ext(ANY, "apply", 1, 1, apply).inl().add(t);
    ext(ANY, "run", 1, 1, run_ext).inl().add(t);
    top(KOTLIN, "run", 1, 1, run_top).inl().add(t);
    top(KOTLIN, "with", 2, 2, with).inl().add(t);
    ext(ANY, "takeIf", 1, 1, take_if).inl().add(t);
    ext(ANY, "takeUnless", 1, 1, take_unless).inl().add(t);
    top(KOTLIN, "repeat", 2, 2, repeat).inl().add(t);
    top(KOTLIN, "require", 1, 2, require).inl().d("a failing require stops the rule (IllegalArgumentException)").add(t);
    top(KOTLIN, "check", 1, 2, check).inl().d("a failing check stops the rule (IllegalStateException)").add(t);
    top(KOTLIN, "requireNotNull", 1, 2, require_not_null).inl().add(t);
    top(KOTLIN, "checkNotNull", 1, 2, check_not_null).inl().add(t);
    top(KOTLIN, "error", 1, 1, error).d("always stops the rule (IllegalStateException)").add(t);
    top(KOTLIN, "TODO", 0, 1, todo).add(t);
    top(KOTLIN, "println", 0, 1, refused).refused(RefusalKind::IoEnv).add(t);
    top(KOTLIN, "print", 1, 1, refused).refused(RefusalKind::IoEnv).add(t);
    top(KOTLIN, "runCatching", 1, 1, refused).refused(RefusalKind::TryCatch).add(t);
    ext(ANY, "runCatching", 1, 1, refused).refused(RefusalKind::TryCatch).add(t);
    top(KOTLIN, "lazy", 1, 2, lazy).d("evaluated on first `value`").add(t);
    prop(&[B::Lazy], "value", lazy_value).add(t);
    ctor(KOTLIN, "Pair", 2, 2, pair_ctor).add(t);
    ext(ANY, "to", 1, 1, to).d("`a to b`").add(t);
    ctor(KOTLIN, "Triple", 3, 3, triple_ctor).add(t);
    prop(&[B::Pair, B::Triple], "first", part).data(0).add(t);
    prop(&[B::Pair, B::Triple], "second", part).data(1).add(t);
    prop(&[B::Triple], "third", part).data(2).add(t);
    for (i, n) in ["component1", "component2"].into_iter().enumerate() {
        mem(&[B::Pair, B::Triple, B::MapEntry, B::IndexedValue], n, 0, 0, part).data(i as u32).add(t);
    }
    mem(&[B::Triple], "component3", 0, 0, part).data(2).add(t);
    ext(&[B::Pair, B::Triple], "toList", 0, 0, pair_to_list).add(t);
    prop(&[B::MapEntry], "key", entry_member).data(0).add(t);
    prop(&[B::MapEntry], "value", entry_member).data(1).add(t);
    prop(&[B::IndexedValue], "index", indexed_member).data(0).add(t);
    prop(&[B::IndexedValue], "value", indexed_member).data(1).add(t);
    let _ = eprop;
}
