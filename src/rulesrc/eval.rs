//! The evaluator. **Frozen interface (E0); owner: P-eval.** A tree-walking interpreter over
//! `ir::Program`, one `Interp` per rule instance per file (detekt makes one rule instance per
//! file), on the worker thread that checks the file.
//!
//! Frozen: `Interp`'s public functions (what P-detekt calls), its `allow::Host` implementation
//! (what rows call) and `RuleVisitor` (what the walker calls). Everything else is P-eval's to
//! design. Semantics the evaluator owns (`docs/RULESRC.md`, "Evaluator"): dispatch on the
//! run-time class (`Value::Psi` carries the element's PSI class through `PsiView::class`);
//! virtual members across project base classes and the host base (`Rule`); objects, companions
//! and globals initialised on first use, once per `Interp`; closures that read and write
//! enclosing locals; non-local `return`, labelled `break` / `continue`; `when`, `if`, loops;
//! 32-bit wrapping `Int`; UTF-16 strings; exceptions as stops; budgets.
//!
//! E0: every evaluation stops `Unsupported` (nothing is admitted, so nothing reaches it).

#![allow(dead_code)]

use super::allow::{BuiltinClass, Host, Table};
use super::ir::{ClassId, ClassRef, FunId, GlobalId, Pos, Program, RuleEntry, Ty};
use super::psi::{visit, FileCx, PsiId, VisitMethod, VisitorHost};
use super::spec::{ApiGen, Budget, Budgets, Stop, StopKind, BUDGETS};
use super::value::{KStr, Res, Unwind, Value};

/// The evaluator of one rule instance on one file (or on no file, for the inventory).
pub struct Interp<'a> {
    pub program: &'a Program,
    pub table: &'static Table,
    gen: ApiGen,
    file: Option<FileCx<'a>>,
    budgets: Budgets,
    steps: u64,
    depth: u32,
    /// Lazily initialised globals and objects, by id.
    globals: Vec<Option<Value>>,
    objects: Vec<Option<Value>>,
    /// The position being evaluated, for stops.
    pos: Pos,
}

const NOT_YET: &str = "the evaluator is not implemented yet";

impl<'a> Interp<'a> {
    pub fn new(program: &'a Program, gen: ApiGen, file: Option<FileCx<'a>>) -> Interp<'a> {
        Interp { program, table: Table::global(), gen, file, budgets: BUDGETS, steps: 0, depth: 0, globals: vec![None; program.globals.len()], objects: vec![None; program.classes.len()], pos: Pos::default() }
    }

    /// The same with other budgets (tests).
    pub fn with_budgets(mut self, budgets: Budgets) -> Interp<'a> {
        self.budgets = budgets;
        self
    }

    /// Steps spent so far (for `check --stats`).
    pub fn steps(&self) -> u64 {
        self.steps
    }

    /// A rule instance: `entry.factory` run (the provider's lambda or the constructor), with the
    /// rule's `Config` as its argument where it takes one. The value is an `Obj` whose
    /// `base` holds the detekt host part (`detekt::RuleBase`), set by the host constructor rows.
    pub fn instantiate(&mut self, _entry: &RuleEntry, _config: Value) -> Res<Value> {
        Err(self.stop(Stop::unsupported(NOT_YET)))
    }

    /// `Class(args)`: primary constructor, superclass constructor (project or host) first, then
    /// property initialisers and `init` blocks in declaration order.
    pub fn construct(&mut self, _class: ClassId, _args: &[Value]) -> Res<Value> {
        Err(self.stop(Stop::unsupported(NOT_YET)))
    }

    /// Call a project function with its receivers (`[dispatch, extension]`) and positional
    /// arguments (defaults filled by the callee).
    pub fn call_fun(&mut self, _fun: FunId, _this: [Option<Value>; 2], _args: &[Value]) -> Res<Value> {
        Err(self.stop(Stop::unsupported(NOT_YET)))
    }

    /// An object's or companion's instance, created on first use.
    pub fn object(&mut self, _class: ClassId) -> Res<Value> {
        Err(self.stop(Stop::unsupported(NOT_YET)))
    }

    /// A global's value, initialised on first use.
    pub fn global(&mut self, _g: GlobalId) -> Res<Value> {
        Err(self.stop(Stop::unsupported(NOT_YET)))
    }

    /// The stop an `Unwind` that escaped a whole entry point stands for (`return`, `break` and
    /// `continue` cannot escape a function the evaluator called: that is an evaluator bug,
    /// reported as `Unsupported`).
    pub fn into_stop(u: Unwind) -> Stop {
        match u {
            Unwind::Stop(s) => *s,
            _ => Stop::unsupported("control flow escaped its function"),
        }
    }
}

impl Host for Interp<'_> {
    fn gen(&self) -> ApiGen {
        self.gen
    }

    fn file(&self) -> Option<FileCx<'_>> {
        self.file
    }

    fn budgets(&self) -> Budgets {
        self.budgets
    }

    fn invoke(&mut self, _f: &Value, _args: &[Value]) -> Res<Value> {
        Err(self.stop(Stop::unsupported(NOT_YET)))
    }

    fn invoke_with_receiver(&mut self, _f: &Value, _recv: Value, _args: &[Value]) -> Res<Value> {
        Err(self.stop(Stop::unsupported(NOT_YET)))
    }

    fn call_member(&mut self, _recv: &Value, _name: &str, _args: &[Value]) -> Res<Value> {
        Err(self.stop(Stop::unsupported(NOT_YET)))
    }

    fn get_member(&mut self, _recv: &Value, _name: &str) -> Res<Value> {
        Err(self.stop(Stop::unsupported(NOT_YET)))
    }

    fn equals(&mut self, _a: &Value, _b: &Value) -> Res<bool> {
        Err(self.stop(Stop::unsupported(NOT_YET)))
    }

    fn hash(&mut self, _v: &Value) -> Res<u64> {
        Err(self.stop(Stop::unsupported(NOT_YET)))
    }

    fn to_kstring(&mut self, _v: &Value) -> Res<KStr> {
        Err(self.stop(Stop::unsupported(NOT_YET)))
    }

    fn compare(&mut self, _a: &Value, _b: &Value) -> Res<std::cmp::Ordering> {
        Err(self.stop(Stop::unsupported(NOT_YET)))
    }

    fn class_of(&self, v: &Value) -> ClassRef {
        match (v, self.file) {
            (Value::Psi(n), Some(f)) => ClassRef::Psi(f.view.class(*n)),
            _ => ClassRef::Builtin(BuiltinClass::Any),
        }
    }

    fn is_instance(&self, _v: &Value, _ty: &Ty) -> bool {
        false
    }

    fn is_subclass(&self, a: ClassRef, b: ClassRef) -> bool {
        a == b
    }

    fn class_name(&self, _c: ClassRef) -> String {
        String::new()
    }

    fn tick(&mut self, n: u64) -> Res<()> {
        self.steps += n;
        if self.steps > self.budgets.steps {
            return Err(self.stop(Stop::new(StopKind::Budget(Budget::Steps), "")));
        }
        Ok(())
    }

    fn stop(&self, mut s: Stop) -> Unwind {
        if s.at.is_none() && self.pos != Pos::default() {
            s.at = Some(self.program.loc(self.pos));
        }
        Unwind::Stop(Box::new(s))
    }

    fn accept(&mut self, node: PsiId, visitor: &Value) -> Res<()> {
        let Some(file) = self.file else { return Ok(()) };
        let gen = self.gen;
        let mut host = RuleVisitor { interp: self, visitor: visitor.clone() };
        visit::accept(file.view, gen, node, &mut host)
    }

    fn default_visit(&mut self, method: VisitMethod, node: PsiId, visitor: &Value) -> Res<()> {
        let Some(file) = self.file else { return Ok(()) };
        let gen = self.gen;
        let mut host = RuleVisitor { interp: self, visitor: visitor.clone() };
        visit::default_visit(file.view, gen, method, node, &mut host)
    }
}

/// The walker's view of a rule instance: its overrides of visitor methods (the instance's
/// class's, inherited from project base classes included).
pub struct RuleVisitor<'i, 'a> {
    pub interp: &'i mut Interp<'a>,
    pub visitor: Value,
}

impl VisitorHost for RuleVisitor<'_, '_> {
    fn call_override(&mut self, _m: VisitMethod, _node: PsiId) -> Res<bool> {
        Ok(false)
    }

    fn tick(&mut self) -> Res<()> {
        self.interp.tick(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_e0_evaluator_stops_instead_of_guessing() {
        let p = Program::default();
        let mut i = Interp::new(&p, ApiGen::V2, None);
        let Err(u) = i.construct(0, &[]) else { panic!("constructed") };
        assert_eq!(Interp::into_stop(u).kind, StopKind::Unsupported);
        assert!(i.tick(BUDGETS.steps).is_ok());
        let Err(u) = i.tick(1) else { panic!("no budget stop") };
        assert_eq!(Interp::into_stop(u).kind, StopKind::Budget(Budget::Steps));
    }
}
