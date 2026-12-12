//! Test support for the evaluator: a builder of hand-made `ir::Program`s (lowering is P-lower's,
//! built concurrently: these tests coordinate with it only through the frozen IR) and a small
//! test-only builtin table (`println`, a few collection and scope functions). The rows here are
//! scaffolding for the language tests, not P-stdlib's rows: they are never registered globally.

#![allow(dead_code)]

use crate::rulesrc::allow::{Args, Arity, BuiltinClass, Evidence, Gens, Host, HostClass, MemberKind, Owner, Row, RowId, RowStatus, Source, Table};
use crate::rulesrc::eval::Interp;
use crate::rulesrc::ir::*;
use crate::rulesrc::spec::{ApiGen, Budgets, Stop, BUDGETS};
use crate::rulesrc::value::*;
use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, OnceLock};

thread_local! {
    static OUT: RefCell<String> = const { RefCell::new(String::new()) };
}

/// What `println` printed since the last call.
pub fn take_out() -> String {
    OUT.with(|o| std::mem::take(&mut *o.borrow_mut()))
}

type R = Result<Value, Unwind>;

fn println(h: &mut dyn Host, a: Args<'_>) -> R {
    let s = match a.get(0) {
        Some(v) => h.to_kstring(v)?.to_string_lossy(),
        None => String::new(),
    };
    OUT.with(|o| {
        let mut o = o.borrow_mut();
        o.push_str(&s);
        o.push('\n');
    });
    Ok(Value::Unit)
}

fn all(a: &Args<'_>) -> Vec<Value> {
    a.args.iter().map(|v| v.clone().unwrap_or(Value::Null)).collect()
}

fn list_of(_: &mut dyn Host, a: Args<'_>) -> R {
    Ok(Value::list(all(&a)))
}

fn mutable_list_of(_: &mut dyn Host, a: Args<'_>) -> R {
    Ok(Value::mutable_list(all(&a)))
}

fn set_of(h: &mut dyn Host, a: Args<'_>) -> R {
    SetVal::of(h, all(&a), a.data == 0)
}

fn pairs(h: &mut dyn Host, a: &Args<'_>) -> Result<Vec<(Value, Value)>, Unwind> {
    all(a)
        .into_iter()
        .map(|p| match p {
            Value::Pair(p) => Ok((p.0.clone(), p.1.clone())),
            _ => Err(h.stop(Stop::unsupported("mapOf of a non-pair"))),
        })
        .collect()
}

fn map_of(h: &mut dyn Host, a: Args<'_>) -> R {
    let ps = pairs(h, &a)?;
    MapVal::of(h, ps, a.data == 0)
}

fn to(_: &mut dyn Host, a: Args<'_>) -> R {
    Ok(Value::Pair(Rc::new((a.this(), a.arg(0)))))
}

fn items(h: &mut dyn Host, v: &Value) -> Result<Vec<Value>, Unwind> {
    match v {
        Value::List(l) => Ok(l.borrow().items.clone()),
        Value::Set(s) => Ok(s.borrow().items.clone()),
        Value::Range(r) => Ok(r.iter().map(Value::Int).collect()),
        _ => Err(h.stop(Stop::unsupported("not iterable"))),
    }
}

fn for_each(h: &mut dyn Host, a: Args<'_>) -> R {
    let f = a.arg(0);
    for x in items(h, &a.this())? {
        h.invoke(&f, &[x])?;
    }
    Ok(Value::Unit)
}

fn map(h: &mut dyn Host, a: Args<'_>) -> R {
    let f = a.arg(0);
    let mut out = Vec::new();
    for x in items(h, &a.this())? {
        out.push(h.invoke(&f, &[x])?);
    }
    Ok(Value::list(out))
}

fn let_(h: &mut dyn Host, a: Args<'_>) -> R {
    h.invoke(&a.arg(0), &[a.this()])
}

fn apply(h: &mut dyn Host, a: Args<'_>) -> R {
    h.invoke_with_receiver(&a.arg(0), a.this(), &[])?;
    Ok(a.this())
}

fn run_row(h: &mut dyn Host, a: Args<'_>) -> R {
    h.invoke(&a.arg(0), &[])
}

/// The address of a local of the row: how deep the native stack is where a program calls it.
fn stack_addr(_: &mut dyn Host, _: Args<'_>) -> R {
    let x = 0u8;
    Ok(Value::Long(std::hint::black_box(&x) as *const u8 as i64))
}

fn with_index(h: &mut dyn Host, a: Args<'_>) -> R {
    let xs = items(h, &a.this())?;
    Ok(Value::list(xs.into_iter().enumerate().map(|(i, v)| Value::Host(Rc::new(IndexedVal { index: i as i32, value: v }))).collect()))
}

fn length(h: &mut dyn Host, a: Args<'_>) -> R {
    match a.this() {
        Value::Str(s) => Ok(Value::Int(s.len() as i32)),
        _ => Err(h.stop(Stop::unsupported("length"))),
    }
}

fn lazy(_: &mut dyn Host, a: Args<'_>) -> R {
    Ok(LazyVal::new(a.arg(0)))
}

fn ise(_: &mut dyn Host, a: Args<'_>) -> R {
    let message = match a.get(0) {
        Some(Value::Str(s)) => Some(s.clone()),
        _ => None,
    };
    Ok(Value::Host(Rc::new(ThrowableVal { name: "IllegalStateException", message })))
}

fn down_to(h: &mut dyn Host, a: Args<'_>) -> R {
    match (a.this(), a.arg(0)) {
        (Value::Int(x), Value::Int(y)) => Ok(Value::Range(IntRange { first: x, last: y, step: -1 })),
        _ => Err(h.stop(Stop::unsupported("downTo"))),
    }
}

fn step(h: &mut dyn Host, a: Args<'_>) -> R {
    match (a.this(), a.arg(0)) {
        (Value::Range(r), Value::Int(s)) if s > 0 => Ok(Value::Range(IntRange { step: if r.step > 0 { s } else { -s }, ..r })),
        _ => Err(h.stop(Stop::unsupported("step"))),
    }
}

fn plus_assign(h: &mut dyn Host, a: Args<'_>) -> R {
    match a.this() {
        Value::List(l) if !l.borrow().read_only => {
            check_size(h, l.borrow().items.len() + 1)?;
            l.borrow_mut().items.push(a.arg(0));
            Ok(Value::Unit)
        }
        _ => Err(h.stop(Stop::unsupported("plusAssign"))),
    }
}

fn add(h: &mut dyn Host, a: Args<'_>) -> R {
    plus_assign(h, a)?;
    Ok(Value::Bool(true))
}

fn list_size(_: &mut dyn Host, a: Args<'_>) -> R {
    match a.this() {
        Value::List(l) => Ok(Value::Int(l.borrow().items.len() as i32)),
        _ => Ok(Value::Int(0)),
    }
}

fn generate_sequence(_: &mut dyn Host, a: Args<'_>) -> R {
    Ok(Value::Seq(Rc::new(SeqVal { source: SeqSource::Generate { seed: a.arg(0), next: a.arg(1) }, ops: Vec::new() })))
}

fn as_sequence(h: &mut dyn Host, a: Args<'_>) -> R {
    let xs = items(h, &a.this())?;
    Ok(Value::Seq(Rc::new(SeqVal { source: SeqSource::Of(xs), ops: Vec::new() })))
}

fn seq_op(h: &mut dyn Host, a: Args<'_>) -> R {
    let Value::Seq(s) = a.this() else { return Err(h.stop(Stop::unsupported("not a sequence"))) };
    let f = a.arg(0);
    let op = match a.data {
        0 => SeqOp::Map(f),
        1 => SeqOp::Filter(f),
        2 => SeqOp::TakeWhile(f),
        3 => match f {
            Value::Int(n) => SeqOp::Take(n as u32),
            _ => return Err(h.stop(Stop::unsupported("take"))),
        },
        _ => SeqOp::Distinct,
    };
    let src = match &s.source {
        SeqSource::Of(v) => SeqSource::Of(v.clone()),
        SeqSource::Values(v) => SeqSource::Values(v.clone()),
        SeqSource::Generate { seed, next } => SeqSource::Generate { seed: seed.clone(), next: next.clone() },
        SeqSource::Parents { from, with_self } => SeqSource::Parents { from: *from, with_self: *with_self },
    };
    let mut ops: Vec<SeqOp> = Vec::new();
    for o in &s.ops {
        ops.push(match o {
            SeqOp::Map(f) => SeqOp::Map(f.clone()),
            SeqOp::Filter(f) => SeqOp::Filter(f.clone()),
            SeqOp::TakeWhile(f) => SeqOp::TakeWhile(f.clone()),
            SeqOp::Take(n) => SeqOp::Take(*n),
            _ => SeqOp::Distinct,
        });
    }
    ops.push(op);
    Ok(Value::Seq(Rc::new(SeqVal { source: src, ops })))
}

fn seq_to_list(h: &mut dyn Host, a: Args<'_>) -> R {
    let Value::Seq(s) = a.this() else { return Err(h.stop(Stop::unsupported("not a sequence"))) };
    Ok(Value::list(SeqIter::new(&s).collect(h)?))
}

/// The host part of a test rule: what `report` adds.
pub struct TestBase {
    pub reports: RefCell<Vec<String>>,
    pub id: String,
}

impl HostValue for TestBase {
    fn class(&self) -> ClassRef {
        ClassRef::Host(HostClass::Rule)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn shared_state(&self, s: &mut dyn crate::rulesrc::value::StateSink) {
        s.mutable();
        s.data(self.reports.borrow().len() as u64);
    }
}

fn rule_ctor(h: &mut dyn Host, a: Args<'_>) -> R {
    let id = match a.get(0) {
        Some(v) => h.to_kstring(v)?.to_string_lossy(),
        None => String::new(),
    };
    Ok(Value::Host(Rc::new(TestBase { reports: RefCell::new(Vec::new()), id })))
}

fn base_of(v: &Value) -> Option<Rc<dyn HostValue>> {
    match v {
        Value::Obj(o) => o.base.borrow().clone(),
        _ => None,
    }
}

fn report(h: &mut dyn Host, a: Args<'_>) -> R {
    let msg = h.to_kstring(&a.arg(0))?.to_string_lossy();
    let base = base_of(&a.this());
    match base.as_ref().and_then(|b| b.as_any().downcast_ref::<TestBase>()) {
        Some(b) => {
            b.reports.borrow_mut().push(msg);
            Ok(Value::Unit)
        }
        None => Err(h.stop(Stop::unsupported("report without a rule base"))),
    }
}

fn rule_id(h: &mut dyn Host, a: Args<'_>) -> R {
    let base = base_of(&a.this());
    match base.as_ref().and_then(|b| b.as_any().downcast_ref::<TestBase>()) {
        Some(b) => Ok(Value::str(&b.id)),
        None => Err(h.stop(Stop::unsupported("ruleId without a rule base"))),
    }
}

fn pre_visit(_: &mut dyn Host, _: Args<'_>) -> R {
    Ok(Value::Unit)
}

fn psi_accept(h: &mut dyn Host, a: Args<'_>) -> R {
    let Value::Psi(n) = a.this() else { return Err(h.stop(Stop::unsupported("accept"))) };
    h.accept(n, &a.arg(0))?;
    Ok(Value::Unit)
}

fn constant(_: &mut dyn Host, a: Args<'_>) -> R {
    Ok(Value::Int(a.data as i32))
}

fn ident(h: &mut dyn Host, a: Args<'_>) -> R {
    // `Holder.twice(x)`: a static method.
    match a.arg(0) {
        Value::Int(i) => Ok(Value::Int(i * 2)),
        _ => Err(h.stop(Stop::unsupported("twice"))),
    }
}

fn row(owner: Owner, name: &'static str, kind: MemberKind, arity: Arity, f: BuiltinFn) -> Row {
    Row { source: Source::Stdlib, owner, name, kind, arity, params: &[], extension: false, import: None, gens: Gens::Both, status: RowStatus::Verified, evidence: Evidence::Conformance, inline: false, f, data: 0, doc: "test row", implicit: None }
}

type BuiltinFn = fn(&mut dyn Host, Args<'_>) -> Result<Value, Unwind>;

const VAR: Arity = Arity { min: 0, max: u8::MAX };

fn cls(b: BuiltinClass) -> Owner {
    Owner::Class(ClassRef::Builtin(b))
}

/// The test table.
pub fn table() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| {
        use BuiltinClass as B;
        use MemberKind::*;
        let mut t = Table::new();
        let top = Owner::TopLevel("kotlin");
        t.add(row(top, "println", Function, Arity::range(0, 1), println));
        t.add(row(top, "listOf", Function, VAR, list_of));
        t.add(row(top, "mutableListOf", Function, VAR, mutable_list_of));
        t.add(row(top, "setOf", Function, VAR, set_of));
        t.add(Row { data: 1, ..row(top, "mutableSetOf", Function, VAR, set_of) });
        t.add(row(top, "mapOf", Function, VAR, map_of));
        t.add(Row { data: 1, ..row(top, "mutableMapOf", Function, VAR, map_of) });
        t.add(Row { extension: true, ..row(cls(B::Any), "to", Method, Arity::exactly(1), to) });
        t.add(Row { inline: true, extension: true, ..row(cls(B::Iterable), "forEach", Method, Arity::exactly(1), for_each) });
        t.add(Row { inline: true, extension: true, ..row(cls(B::Iterable), "map", Method, Arity::exactly(1), map) });
        t.add(Row { inline: true, extension: true, ..row(cls(B::Any), "let", Method, Arity::exactly(1), let_) });
        t.add(Row { inline: true, extension: true, ..row(cls(B::Any), "apply", Method, Arity::exactly(1), apply) });
        t.add(Row { inline: true, ..row(top, "run", Function, Arity::exactly(1), run_row) });
        t.add(Row { extension: true, ..row(cls(B::Iterable), "withIndex", Method, Arity::exactly(0), with_index) });
        t.add(row(cls(B::String), "length", Property, Arity::exactly(0), length));
        t.add(row(top, "lazy", Function, Arity::exactly(1), lazy));
        t.add(row(top, "stackAddr", Function, Arity::exactly(0), stack_addr));
        t.add(row(top, "IllegalStateException", Constructor, Arity::range(0, 1), ise));
        t.add(Row { extension: true, ..row(cls(B::Int), "downTo", Method, Arity::exactly(1), down_to) });
        t.add(Row { extension: true, ..row(cls(B::IntRange), "step", Method, Arity::exactly(1), step) });
        t.add(Row { extension: true, ..row(cls(B::MutableList), "plusAssign", Method, Arity::exactly(1), plus_assign) });
        t.add(row(cls(B::MutableList), "add", Method, Arity::exactly(1), add));
        t.add(row(cls(B::List), "size", Property, Arity::exactly(0), list_size));
        t.add(row(top, "generateSequence", Function, Arity::exactly(2), generate_sequence));
        t.add(Row { extension: true, ..row(cls(B::Iterable), "asSequence", Method, Arity::exactly(0), as_sequence) });
        t.add(Row { data: 0, ..row(cls(B::Sequence), "map", Method, Arity::exactly(1), seq_op) });
        t.add(Row { data: 1, ..row(cls(B::Sequence), "filter", Method, Arity::exactly(1), seq_op) });
        t.add(Row { data: 2, ..row(cls(B::Sequence), "takeWhile", Method, Arity::exactly(1), seq_op) });
        t.add(Row { data: 3, ..row(cls(B::Sequence), "take", Method, Arity::exactly(1), seq_op) });
        t.add(Row { data: 4, ..row(cls(B::Sequence), "distinct", Method, Arity::exactly(0), seq_op) });
        t.add(row(cls(B::Sequence), "toList", Method, Arity::exactly(0), seq_to_list));
        t.add(Row { source: Source::Detekt, params: &["id"], ..row(Owner::Class(ClassRef::Host(HostClass::Rule)), "Rule", Constructor, Arity::range(0, 1), rule_ctor) });
        t.add(Row { source: Source::Detekt, ..row(Owner::Class(ClassRef::Host(HostClass::Rule)), "report", Method, Arity::exactly(1), report) });
        t.add(Row { source: Source::Detekt, ..row(Owner::Class(ClassRef::Host(HostClass::Rule)), "ruleId", Property, Arity::exactly(0), rule_id) });
        t.add(Row { source: Source::Detekt, ..row(Owner::Class(ClassRef::Host(HostClass::Rule)), "preVisit", Method, Arity::exactly(1), pre_visit) });
        t.add(Row { source: Source::Psi, ..row(Owner::Class(ClassRef::Psi(crate::rulesrc::psi::PsiClass::PSI_ELEMENT)), "accept", Method, Arity::exactly(1), psi_accept) });
        t.add(Row { source: Source::Psi, data: 42, ..row(Owner::Class(ClassRef::Host(HostClass::KtTokens)), "ANSWER", Constant, Arity::exactly(0), constant) });
        t.add(Row { source: Source::Psi, ..row(Owner::Class(ClassRef::Host(HostClass::KtPsiUtil)), "twice", Static, Arity::exactly(1), ident) });
        t.add(Row { status: RowStatus::Refused(crate::rulesrc::spec::RefusalKind::CommentNavigation), ..row(cls(B::Any), "refusedThing", Method, Arity::exactly(0), pre_visit) });
        t.add(Row { status: RowStatus::Unverified, evidence: Evidence::None, ..row(cls(B::Any), "pendingThing", Method, Arity::exactly(0), pre_visit) });
        t
    })
}

/// The first test row of a name.
pub fn r(name: &str) -> RowId {
    let t = table();
    *t.named(name).first().unwrap_or_else(|| panic!("no test row {name}"))
}

/// A part of a template.
pub enum P<'a> {
    S(&'a str),
    E(ExprId),
}

/// A program under construction.
pub struct B {
    pub p: Program,
    line: u32,
}

impl Default for B {
    fn default() -> Self {
        B::new()
    }
}

impl B {
    pub fn new() -> B {
        B { p: Program { gen: Some(ApiGen::V2), files: vec![Arc::from("rules/src/main/kotlin/T.kt")], ..Program::default() }, line: 0 }
    }

    pub fn sym(&mut self, s: &str) -> Sym {
        if let Some(i) = self.p.syms.iter().position(|x| &**x == s) {
            return i as Sym;
        }
        self.p.syms.push(Arc::from(s));
        (self.p.syms.len() - 1) as Sym
    }

    pub fn e(&mut self, expr: Expr) -> ExprId {
        self.line += 1;
        self.p.exprs.push(Node { expr, pos: Pos { file: 0, line: self.line, col: 1 } });
        (self.p.exprs.len() - 1) as ExprId
    }

    pub fn int(&mut self, i: i32) -> ExprId {
        self.e(Expr::Lit(Lit::Int(i)))
    }

    pub fn long(&mut self, i: i64) -> ExprId {
        self.e(Expr::Lit(Lit::Long(i)))
    }

    pub fn dbl(&mut self, d: f64) -> ExprId {
        self.e(Expr::Lit(Lit::Double(d)))
    }

    pub fn bool(&mut self, b: bool) -> ExprId {
        self.e(Expr::Lit(Lit::Bool(b)))
    }

    pub fn chr(&mut self, c: char) -> ExprId {
        let mut u = [0u16; 2];
        let n = c.encode_utf16(&mut u)[0];
        self.e(Expr::Lit(Lit::Char(n)))
    }

    pub fn unit_char(&mut self, u: u16) -> ExprId {
        self.e(Expr::Lit(Lit::Char(u)))
    }

    pub fn s(&mut self, s: &str) -> ExprId {
        let y = self.sym(s);
        self.e(Expr::Lit(Lit::Str(y)))
    }

    pub fn null(&mut self) -> ExprId {
        self.e(Expr::Lit(Lit::Null))
    }

    pub fn unit(&mut self) -> ExprId {
        self.e(Expr::Lit(Lit::Unit))
    }

    pub fn tmpl(&mut self, parts: &[P<'_>]) -> ExprId {
        let ps: Vec<TemplatePart> = parts
            .iter()
            .map(|p| match p {
                P::S(s) => TemplatePart::Str(self.sym(s)),
                P::E(e) => TemplatePart::Expr(*e),
            })
            .collect();
        self.e(Expr::Template(ps.into()))
    }

    pub fn loc(&mut self, slot: u16) -> ExprId {
        self.e(Expr::Local(VarRef { depth: 0, slot }))
    }

    pub fn up(&mut self, depth: u16, slot: u16) -> ExprId {
        self.e(Expr::Local(VarRef { depth, slot }))
    }

    pub fn let_(&mut self, slot: u16, init: ExprId) -> ExprId {
        self.e(Expr::Let { slot, init: Some(init), delegated: false })
    }

    pub fn set(&mut self, slot: u16, value: ExprId) -> ExprId {
        self.e(Expr::Assign { target: LValue::Local(VarRef { depth: 0, slot }), value })
    }

    pub fn set_up(&mut self, depth: u16, slot: u16, value: ExprId) -> ExprId {
        self.e(Expr::Assign { target: LValue::Local(VarRef { depth, slot }), value })
    }

    pub fn aug(&mut self, target: LValue, op: BinOp, value: ExprId) -> ExprId {
        self.e(Expr::AugAssign { target, op, value, mode: AugMode::Reassign })
    }

    pub fn inc(&mut self, target: LValue, delta: i8, prefix: bool) -> ExprId {
        self.e(Expr::IncDec { target, delta, prefix })
    }

    pub fn this_(&mut self, depth: u16) -> ExprId {
        self.e(Expr::This(ThisRef { depth, slot: RecvSlot::Dispatch }))
    }

    pub fn ext_this(&mut self, depth: u16) -> ExprId {
        self.e(Expr::This(ThisRef { depth, slot: RecvSlot::Extension }))
    }

    pub fn get(&mut self, recv: ExprId, name: &str) -> ExprId {
        let n = self.sym(name);
        self.e(Expr::Get { recv: Recv::Expr(recv), name: n, safe: false })
    }

    pub fn safe_get(&mut self, recv: ExprId, name: &str) -> ExprId {
        let n = self.sym(name);
        self.e(Expr::Get { recv: Recv::Expr(recv), name: n, safe: true })
    }

    pub fn get_this(&mut self, name: &str) -> ExprId {
        let n = self.sym(name);
        self.e(Expr::Get { recv: Recv::This(ThisRef { depth: 0, slot: RecvSlot::Dispatch }), name: n, safe: false })
    }

    pub fn args(&mut self, args: &[ExprId]) -> Box<[Arg]> {
        args.iter().map(|&value| Arg { name: None, value, spread: false }).collect()
    }

    pub fn named(&mut self, args: &[(Option<&str>, ExprId)]) -> Box<[Arg]> {
        args.iter().map(|&(n, value)| Arg { name: n.map(|n| self.sym(n)), value, spread: false }).collect()
    }

    pub fn call(&mut self, callee: Callee, recv: Recv, args: &[ExprId]) -> ExprId {
        let args = self.args(args);
        self.e(Expr::Call { callee, recv, safe: false, args, type_args: Box::new([]) })
    }

    pub fn call_named(&mut self, callee: Callee, recv: Recv, args: &[(Option<&str>, ExprId)]) -> ExprId {
        let args = self.named(args);
        self.e(Expr::Call { callee, recv, safe: false, args, type_args: Box::new([]) })
    }

    /// A top-level test row.
    pub fn top(&mut self, name: &str, args: &[ExprId]) -> ExprId {
        self.call(Callee::Builtin(r(name)), Recv::None, args)
    }

    pub fn pr(&mut self, arg: ExprId) -> ExprId {
        self.top("println", &[arg])
    }

    pub fn pr_s(&mut self, s: &str) -> ExprId {
        let x = self.s(s);
        self.pr(x)
    }

    /// `recv.name(args)`, dispatched at run time.
    pub fn m(&mut self, recv: ExprId, name: &str, args: &[ExprId]) -> ExprId {
        let n = self.sym(name);
        self.call(Callee::Method(n), Recv::Expr(recv), args)
    }

    pub fn safe_m(&mut self, recv: ExprId, name: &str, args: &[ExprId]) -> ExprId {
        let n = self.sym(name);
        let args = self.args(args);
        self.e(Expr::Call { callee: Callee::Method(n), recv: Recv::Expr(recv), safe: true, args, type_args: Box::new([]) })
    }

    pub fn f(&mut self, f: FunId, args: &[ExprId]) -> ExprId {
        self.call(Callee::Fun(f), Recv::None, args)
    }

    pub fn bin(&mut self, op: BinOp, l: ExprId, r: ExprId) -> ExprId {
        self.e(Expr::Binary { op, l, r })
    }

    pub fn and(&mut self, l: ExprId, r: ExprId) -> ExprId {
        self.e(Expr::Logic { and: true, l, r })
    }

    pub fn or(&mut self, l: ExprId, r: ExprId) -> ExprId {
        self.e(Expr::Logic { and: false, l, r })
    }

    pub fn un(&mut self, op: UnOp, e: ExprId) -> ExprId {
        self.e(Expr::Unary { op, e })
    }

    pub fn block(&mut self, items: &[ExprId]) -> ExprId {
        self.e(Expr::Block(items.into()))
    }

    pub fn if_(&mut self, cond: ExprId, then: ExprId, els: Option<ExprId>) -> ExprId {
        self.e(Expr::If { cond, then, els })
    }

    pub fn lam(&mut self, f: FunId) -> ExprId {
        self.e(Expr::Lambda(f))
    }

    pub fn ret(&mut self, f: FunId, v: Option<ExprId>) -> ExprId {
        self.e(Expr::Return { target: ReturnTarget::Fun(f), value: v })
    }

    pub fn ret_lambda(&mut self, f: FunId, v: Option<ExprId>) -> ExprId {
        self.e(Expr::Return { target: ReturnTarget::Lambda(f), value: v })
    }

    pub fn elvis(&mut self, l: ExprId, r: ExprId) -> ExprId {
        self.e(Expr::Elvis { l, r })
    }

    pub fn ty(&mut self, class: ClassRef, nullable: bool) -> Ty {
        Ty { class, nullable }
    }

    // --- functions and classes ---

    /// A function id to define later (bodies refer to their own function).
    pub fn reserve(&mut self) -> FunId {
        let name = self.sym("<reserved>");
        self.p.funs.push(Fun { name, kind: FunKind::TopLevel, owner: None, receiver: None, params: Box::new([]), frame_size: 0, body: Body::Abstract, mods: Mods::default(), label: None, pos: Pos::default() });
        (self.p.funs.len() - 1) as FunId
    }

    pub fn param(&mut self, name: &str, slot: u16) -> Param {
        Param { name: self.sym(name), slot, default: None, ty: None, destructure: None }
    }

    pub fn dparam(&mut self, name: &str, slot: u16, default: ExprId) -> Param {
        Param { name: self.sym(name), slot, default: Some(default), ty: None, destructure: None }
    }

    /// Define function `f`.
    pub fn def(&mut self, f: FunId, name: &str, kind: FunKind, params: Vec<Param>, frame_size: u16, body: ExprId) {
        let name = self.sym(name);
        let line = self.line;
        let fun = &mut self.p.funs[f as usize];
        *fun = Fun { name, kind, owner: None, receiver: None, params: params.into(), frame_size, body: Body::Expr(body), mods: Mods::default(), label: None, pos: Pos { file: 0, line, col: 1 } };
    }

    pub fn fun_mut(&mut self, f: FunId) -> &mut Fun {
        &mut self.p.funs[f as usize]
    }

    /// A member function of `owner`, added to its methods.
    pub fn method(&mut self, owner: ClassId, f: FunId, name: &str, params: Vec<Param>, frame_size: u16, body: ExprId) {
        self.def(f, name, FunKind::Member, params, frame_size, body);
        self.p.funs[f as usize].owner = Some(owner);
        let c = &mut self.p.classes[owner as usize];
        let mut ms = c.methods.to_vec();
        ms.push(f);
        c.methods = ms.into();
    }

    /// A class id with an empty class to fill in.
    pub fn class(&mut self, name: &str, kind: ClassKind) -> ClassId {
        let n = self.sym(name);
        let fq = self.sym(&format!("t.{name}"));
        self.p.classes.push(Class {
            name: n,
            fq,
            kind,
            data: false,
            sealed: false,
            mods: Mods::default(),
            outer: None,
            inner: false,
            superclass: None,
            interfaces: Box::new([]),
            super_args: Box::new([]),
            ctor_params: Box::new([]),
            ctor_frame: 0,
            fields: Box::new([]),
            init: Box::new([]),
            init_refused: None,
            methods: Box::new([]),
            props: Box::new([]),
            companion: None,
            entries: Box::new([]),
            annotations: Box::new([]),
            pos: Pos { file: 0, line: self.line + 1, col: 1 },
        });
        (self.p.classes.len() - 1) as ClassId
    }

    pub fn cls(&mut self, c: ClassId) -> &mut Class {
        &mut self.p.classes[c as usize]
    }

    /// Add a backing field and a plain property over it; its index.
    pub fn field(&mut self, c: ClassId, name: &str, mutable: bool) -> u16 {
        let n = self.sym(name);
        let cl = &mut self.p.classes[c as usize];
        let mut fs = cl.fields.to_vec();
        fs.push(Field { name: n, mutable, lateinit: false });
        cl.fields = fs.into();
        let i = (cl.fields.len() - 1) as u16;
        let mut ps = cl.props.to_vec();
        ps.push(Prop { name: n, field: Some(i), getter: None, setter: None, delegated: false, mods: Mods::default() });
        cl.props = ps.into();
        i
    }

    pub fn prop_mut(&mut self, c: ClassId, name: &str) -> &mut Prop {
        let n = self.sym(name);
        self.p.classes[c as usize].props.iter_mut().find(|p| p.name == n).expect("no such prop")
    }

    pub fn add_prop(&mut self, c: ClassId, prop: Prop) {
        let cl = &mut self.p.classes[c as usize];
        let mut ps = cl.props.to_vec();
        ps.push(prop);
        cl.props = ps.into();
    }

    pub fn init_step(&mut self, c: ClassId, step: InitStep) {
        let cl = &mut self.p.classes[c as usize];
        let mut v = cl.init.to_vec();
        v.push(step);
        cl.init = v.into();
    }

    /// A field initialised from a constructor parameter slot (`class C(val x: Int)`).
    pub fn ctor_val(&mut self, c: ClassId, name: &str, slot: u16) -> u16 {
        let f = self.field(c, name, false);
        let init = self.loc(slot);
        self.init_step(c, InitStep::Field { field: f, init });
        f
    }

    /// Move later positions down `n` lines (declaration order of globals).
    pub fn line_bump(&mut self, n: u32) {
        self.line += n;
    }

    /// Copy the superclass's backing fields first (`Class::fields` order), without properties.
    pub fn inherit_fields(&mut self, c: ClassId, from: ClassId) {
        let fs = self.p.classes[from as usize].fields.clone();
        let cl = &mut self.p.classes[c as usize];
        let mut v = fs.to_vec();
        v.extend(cl.fields.iter().cloned());
        cl.fields = v.into();
    }

    /// An abstract member (an interface method without a body).
    pub fn abstract_method(&mut self, owner: ClassId, name: &str, params: Vec<Param>) -> FunId {
        let f = self.reserve();
        let u = self.unit();
        self.method(owner, f, name, params, 0, u);
        self.p.funs[f as usize].body = Body::Abstract;
        self.p.funs[f as usize].mods.abstract_ = true;
        f
    }

    /// `Obj.name` / `Companion.name`.
    pub fn obj_get(&mut self, class: ClassId, name: &str) -> ExprId {
        let n = self.sym(name);
        self.e(Expr::Get { recv: Recv::Object(class), name: n, safe: false })
    }

    /// `Obj.name(args)`.
    pub fn obj_call(&mut self, class: ClassId, name: &str, args: &[ExprId]) -> ExprId {
        let n = self.sym(name);
        self.call(Callee::Method(n), Recv::Object(class), args)
    }

    /// A property as an assignment target.
    pub fn prop_lv(&mut self, recv: Recv, name: &str) -> LValue {
        LValue::Prop { recv, name: self.sym(name) }
    }

    /// A lambda `{ params -> body }`; its id.
    pub fn lambda(&mut self, params: &[&str], frame: u16, body: ExprId) -> FunId {
        let f = self.reserve();
        let ps: Vec<Param> = params.iter().enumerate().map(|(i, n)| self.param(n, i as u16)).collect();
        self.def(f, "", FunKind::Lambda, ps, frame.max(params.len() as u16), body);
        f
    }

    pub fn global(&mut self, name: &str, init: ExprId, const_: bool) -> GlobalId {
        let n = self.sym(name);
        let fq = self.sym(&format!("t.{name}"));
        self.p.globals.push(Global { name: n, fq, const_, mutable: false, init: Body::Expr(init), delegate: false, getter: None, frame_size: 0, pos: Pos { file: 0, line: self.line, col: 1 } });
        (self.p.globals.len() - 1) as GlobalId
    }
}

/// Run function `main` of a program with the test table: what it printed, and how it stopped.
pub fn run(p: &Program, main: FunId) -> (String, Option<Stop>) {
    run_with(p, main, BUDGETS)
}

pub fn run_with(p: &Program, main: FunId, budgets: Budgets) -> (String, Option<Stop>) {
    take_out();
    let mut i = Interp::new(p, ApiGen::V2, None).with_table(table()).with_budgets(budgets);
    let r = i.call_fun(main, [None, None], &[]);
    (take_out(), r.err().map(Interp::into_stop))
}

/// Evaluate one expression in a frame of `slots` slots (no file).
pub fn eval_expr(p: &Program, e: ExprId, slots: u16) -> Result<Value, Stop> {
    let mut i = Interp::new(p, ApiGen::V2, None).with_table(table());
    i.eval_in_new_frame(e, slots).map_err(Interp::into_stop)
}
