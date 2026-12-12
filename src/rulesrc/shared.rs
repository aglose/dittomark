//! State shared across files (`docs/RULESRC.md` section 6.1). Owner: P-eval.
//!
//! detekt runs every rule in one JVM: a top-level property, an object, a companion and an enum's
//! entries are initialised once and keep whatever a rule did to them from one file to the next.
//! greenlight makes a fresh `Interp` per rule per file, so they start as initialised on every
//! file. The two agree exactly when nothing changes them after their initialisation; that is what
//! this module checks, at run time, whatever the path to the change (an alias, a helper function,
//! a scope function, an object's own method, a mutator of any name).
//!
//! When the evaluator finishes initialising one of these *roots* it takes a [`Snapshot`]: every
//! value reachable from it, mutable state by content (a collection's elements, an instance's
//! fields, a closure's captured frame, a `StringBuilder`'s text) and reference values by identity
//! (the snapshot holds them, so an address is never reused while it is compared). After the rule
//! is done with a file, [`Snapshot::same`] compares each root with its snapshot: any difference
//! (an element added and not removed, a field written, a global reassigned, a value replaced by an
//! equal copy) is a stop, so the rule's findings are dropped everywhere. A change undone within
//! the file leaves the next file exactly as detekt would see it, and is not one.
//!
//! A `lazy { }` changes once, from its initialiser to its value, and that is not a change of
//! state detekt could tell apart (the initialiser runs once there, once per file here, with the
//! same result): the value is compared with what it was when it was computed (`Interp`'s
//! `lazy_done`).
//!
//! A walk also says whether the root could change at all ([`Snapshot::mutable`]): a mutable
//! collection, a `var` field, a closure's frame, a builder anywhere in it. Another rule (one that
//! is not run here, or that stopped before it would have) may change such a root in detekt, so a
//! rule that reads one is dropped when any other rule could have run without greenlight seeing it
//! (`run::Session`).

use super::ir::{ClassId, GlobalId, Program};
use super::value::{Env, FunVal, HostValue, LazyState, LazyVal, SeqOp, SeqSource, StateSink, Value};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// What a rule's code can reach in every file: initialised once per JVM in detekt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Root {
    Global(GlobalId),
    Object(ClassId),
    Enum(ClassId),
}

impl Root {
    pub fn describe(&self, p: &Program) -> String {
        match *self {
            Root::Global(g) => format!("top-level property {}", p.sym(p.globals[g as usize].name)),
            Root::Object(c) => format!("object {}", p.sym(p.classes[c as usize].name)),
            Root::Enum(c) => format!("the entries of enum {}", p.sym(p.classes[c as usize].name)),
        }
    }
}

enum Tok {
    /// A value: primitives and strings by value, the rest by identity (`Value::same`).
    V(Value),
    Frame(Env),
    Host(Rc<dyn HostValue>),
    Data(u64),
    Lazy(Rc<dyn HostValue>, LazyTok),
}

enum LazyTok {
    Init(Snapshot),
    Done(Snapshot),
}

/// Everything reachable from a value, as it is now.
#[derive(Default)]
pub struct Snapshot {
    toks: Vec<Tok>,
    /// Whether anything in it can change.
    pub mutable: bool,
    /// Whether anything in it can change in a way the rule's code can read back later: what
    /// one visit of a node can tell a later one (`Interp::withheld_visit`). `mutable` without it:
    /// a rule's findings (only appended; the rule cannot read them) and a config option's cache
    /// (the same value whenever it is filled).
    pub carries: bool,
}

fn addr<T: ?Sized>(r: &Rc<T>) -> usize {
    Rc::as_ptr(r) as *const () as usize
}

/// What `eval`'s `UNINIT` is: a slot not assigned yet.
fn is_uninit(v: &Value) -> bool {
    matches!(v, Value::Class(super::ir::ClassRef::Builtin(super::allow::BuiltinClass::Nothing)))
}

struct Walker<'p> {
    program: &'p Program,
    out: Snapshot,
    seen: HashSet<usize>,
    /// Lazies being walked (outer walks included): a lazy whose value holds itself.
    lazies: Rc<std::cell::RefCell<HashSet<usize>>>,
}

impl<'p> Walker<'p> {
    fn new(program: &'p Program, lazies: Rc<std::cell::RefCell<HashSet<usize>>>) -> Walker<'p> {
        Walker { program, out: Snapshot::default(), seen: HashSet::new(), lazies }
    }

    /// Something that can change, and be read back.
    fn change(&mut self) {
        self.out.mutable = true;
        self.out.carries = true;
    }

    fn first(&mut self, a: usize) -> bool {
        self.seen.insert(a)
    }

    fn walk(&mut self, v: &Value) {
        self.out.toks.push(Tok::V(v.clone()));
        match v {
            Value::List(l) => {
                if self.first(addr(l)) {
                    let b = l.borrow();
                    self.collection(b.read_only, &b.items);
                }
            }
            Value::Set(s) => {
                if self.first(addr(s)) {
                    let b = s.borrow();
                    self.collection(b.read_only, &b.items);
                }
            }
            Value::Map(m) => {
                if self.first(addr(m)) {
                    let b = m.borrow();
                    self.collection(b.read_only, &b.keys);
                    b.values.iter().for_each(|x| self.walk(x));
                }
            }
            Value::Obj(o) => {
                if self.first(addr(o)) {
                    let fields = o.fields.borrow();
                    let decl = self.program.classes.get(o.class as usize).map(|c| &c.fields[..]).unwrap_or(&[]);
                    self.out.toks.push(Tok::Data(fields.len() as u64));
                    for (i, f) in fields.iter().enumerate() {
                        if decl.get(i).is_none_or(|d| d.mutable || d.lateinit) {
                            self.change();
                        }
                        self.walk(f);
                    }
                    match &*o.base.borrow() {
                        Some(h) => self.host(h),
                        None => self.out.toks.push(Tok::Data(0)),
                    }
                }
            }
            Value::Pair(p) => {
                if self.first(addr(p)) {
                    self.walk(&p.0);
                    self.walk(&p.1);
                }
            }
            Value::Triple(t) => {
                if self.first(addr(t)) {
                    self.walk(&t.0);
                    self.walk(&t.1);
                    self.walk(&t.2);
                }
            }
            Value::Seq(s) => {
                if self.first(addr(s)) {
                    match &s.source {
                        SeqSource::Of(xs) | SeqSource::Values(xs) => xs.iter().for_each(|x| self.walk(x)),
                        SeqSource::Generate { seed, next } => {
                            self.walk(seed);
                            self.walk(next);
                        }
                        SeqSource::Parents { .. } => {}
                    }
                    for op in &s.ops {
                        match op {
                            SeqOp::Map(f) | SeqOp::MapNotNull(f) | SeqOp::Filter(f) | SeqOp::FilterNot(f) | SeqOp::FlatMap(f) | SeqOp::TakeWhile(f) | SeqOp::DropWhile(f) => self.walk(f),
                            _ => {}
                        }
                    }
                }
            }
            Value::Fun(f) => {
                if self.first(addr(f)) {
                    match &**f {
                        FunVal::Closure(c) => self.frame(&c.env),
                        FunVal::Builtin { bound: Some(b), .. } | FunVal::Member { bound: Some(b), .. } => self.walk(b),
                        _ => {}
                    }
                }
            }
            Value::Host(h) => self.host_inner(h),
            _ => {}
        }
    }

    fn collection(&mut self, read_only: bool, items: &[Value]) {
        if !read_only {
            self.change();
        }
        self.out.toks.push(Tok::Data(read_only as u64));
        self.out.toks.push(Tok::Data(items.len() as u64));
        items.iter().for_each(|x| self.walk(x));
    }

    /// A closure's frame and the frames it is nested in: a captured `var` is written there.
    fn frame(&mut self, env: &Env) {
        self.out.toks.push(Tok::Frame(env.clone()));
        if !self.first(addr(env)) {
            return;
        }
        {
            let slots = env.slots.borrow();
            self.out.toks.push(Tok::Data(slots.len() as u64));
            for s in slots.iter() {
                if !is_uninit(s) {
                    self.change();
                }
                self.walk(s);
            }
        }
        for t in &env.this {
            match t {
                Some(v) => {
                    self.out.toks.push(Tok::Data(1));
                    self.walk(v);
                }
                None => self.out.toks.push(Tok::Data(0)),
            }
        }
        match &env.parent {
            Some(p) => self.frame(p),
            None => self.out.toks.push(Tok::Data(0)),
        }
    }

    /// A host value that is not a `Value` (an instance's host part).
    fn host(&mut self, h: &Rc<dyn HostValue>) {
        self.out.toks.push(Tok::Host(h.clone()));
        self.host_inner(h);
    }

    fn host_inner(&mut self, h: &Rc<dyn HostValue>) {
        let a = addr(h);
        if !self.first(a) {
            return;
        }
        if let Some(l) = h.as_any().downcast_ref::<LazyVal>() {
            if !self.lazies.borrow_mut().insert(a) {
                return;
            }
            let sub = |w: &mut Walker<'p>, v: &Value| {
                let mut inner = Walker::new(w.program, w.lazies.clone());
                inner.walk(v);
                inner.out
            };
            let t = match &*l.state.borrow() {
                LazyState::Init(f) => LazyTok::Init(sub(self, f)),
                LazyState::Done(v) => LazyTok::Done(sub(self, v)),
                // Being initialised: never the case when a rule is done with a file.
                LazyState::Running => LazyTok::Init(Snapshot { toks: Vec::new(), mutable: true, carries: true }),
            };
            self.lazies.borrow_mut().remove(&a);
            let (LazyTok::Init(s) | LazyTok::Done(s)) = &t;
            if s.mutable {
                self.out.mutable = true;
            }
            if s.carries {
                self.out.carries = true;
            }
            self.out.toks.push(Tok::Lazy(h.clone(), t));
            return;
        }
        h.shared_state(self);
    }
}

impl StateSink for Walker<'_> {
    fn value(&mut self, v: &Value) {
        self.walk(v);
    }

    fn data(&mut self, d: u64) {
        self.out.toks.push(Tok::Data(d));
    }

    fn mutable(&mut self) {
        self.change();
    }

    fn mutable_unread(&mut self) {
        self.out.mutable = true;
    }
}

impl Snapshot {
    /// Everything reachable from `values`.
    pub fn of(program: &Program, values: &[Value]) -> Snapshot {
        let mut w = Walker::new(program, Rc::default());
        w.out.toks.push(Tok::Data(values.len() as u64));
        values.iter().for_each(|v| w.walk(v));
        w.out
    }

    /// Everything reachable from one value (a lazy's, when it is computed).
    pub fn of_value(program: &Program, v: &Value) -> Snapshot {
        let mut w = Walker::new(program, Rc::default());
        w.walk(v);
        w.out
    }

    /// Whether `now` is this snapshot unchanged. `lazy_done` has the snapshot of each lazy's value
    /// taken when it was computed, by the lazy's address.
    pub fn same(&self, now: &Snapshot, lazy_done: &HashMap<usize, Snapshot>) -> bool {
        self.toks.len() == now.toks.len()
            && self.toks.iter().zip(&now.toks).all(|(a, b)| match (a, b) {
                (Tok::V(x), Tok::V(y)) => x.same(y),
                (Tok::Frame(x), Tok::Frame(y)) => Rc::ptr_eq(x, y),
                (Tok::Host(x), Tok::Host(y)) => addr(x) == addr(y),
                (Tok::Data(x), Tok::Data(y)) => x == y,
                (Tok::Lazy(x, s), Tok::Lazy(y, t)) => {
                    addr(x) == addr(y)
                        && match (s, t) {
                            (LazyTok::Init(s), LazyTok::Init(t)) | (LazyTok::Done(s), LazyTok::Done(t)) => s.same(t, lazy_done),
                            (LazyTok::Init(_), LazyTok::Done(t)) => lazy_done.get(&addr(x)).is_some_and(|s| s.same(t, lazy_done)),
                            (LazyTok::Done(_), LazyTok::Init(_)) => false,
                        }
                }
                _ => false,
            })
    }
}

/// The address a lazy is known by in `lazy_done` (its `Rc`'s, as [`Snapshot`] keys it).
pub fn lazy_addr(l: &LazyVal) -> usize {
    l as *const LazyVal as *const () as usize
}
