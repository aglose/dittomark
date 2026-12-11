//! The IR: an admitted rule module, lowered.
//!
//! **Frozen interface (WP01); nothing is lowered in v0.2.4.** WP08 produces a [`Program`] or a
//! [`Refusal`] from the source index and the allow-list; WP09 evaluates a `Program`. The two
//! agree on this file and on nothing else.
//!
//! Rules of the design:
//!
//! - **Whole or not at all.** A rule is lowered completely, with everything it reaches (its
//!   base classes, helpers in other files, constants), or it is refused with the place and the
//!   construct ([`Refusal`]). There is no partial rule: no `Expr` means "unsupported here".
//! - **Names are resolved at load.** Locals are slots, functions and classes are ids; what is
//!   left to run time is the receiver's class ([`Callee::Member`]).
//! - **Every node has its place**, so a stop at run time names the source line.
//! - **Minimal.** A construct gets a variant when its row enters the allow-list with its
//!   conformance evidence, not before. WP08 and WP09 add variants together.

use super::psi::VisitMethod;
use super::spec::SrcLoc;

/// A function of the program: a method, a top-level or extension function, an accessor, a
/// lambda's body.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FunId(pub u32);

/// A class or object of the rule module.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ClassId(pub u32);

/// A local variable or parameter of a function: its index in the frame.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Slot(pub u16);

/// A field of a module class: its index in `Instance::fields`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FieldId(pub u16);

/// A top-level or object property of the module: evaluated once per rule instance, on first use.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct GlobalId(pub u32);

/// A row of an allow-list table (`super::allow`): the index into that table.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RowId(pub u16);

/// Why a rule is not admitted: the first construct outside the allow-list, with its place.
/// `rules --sources` prints it as the rule's blocking construct.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Refusal {
    pub loc: SrcLoc,
    /// The construct as written, shortened: `try { … }`, `.nextSibling`, `analyze(…)`.
    pub construct: String,
    /// The table it is missing from: `language`, `stdlib`, `psi`, `detekt-api`, or a fixed
    /// reason (`needs type resolution`).
    pub reason: &'static str,
}

/// A rule module, lowered: everything its admitted rules reach.
#[derive(Debug, Default)]
pub struct Program {
    pub funs: Vec<Fun>,
    pub classes: Vec<Class>,
    pub globals: Vec<Global>,
    /// The admitted rules, by their inventory ids.
    pub rules: Vec<RuleEntry>,
}

/// An admitted rule: its class and the visitor methods it (or a base class) overrides.
#[derive(Debug)]
pub struct RuleEntry {
    /// `RuleSetSpec::id` and `RuleSpec::id` of the inventory row this is.
    pub set: String,
    pub id: String,
    pub class: ClassId,
    /// Each overridden `visit*` method and the function that is its body. The walker calls the
    /// override where the visitor table dispatches to that method; a body calls
    /// [`ExprKind::SuperVisit`] to go on (omitting it prunes the subtree, as in detekt).
    pub visits: Vec<(VisitMethod, FunId)>,
    /// The constructor: makes the instance from the rule's configuration.
    pub init: FunId,
}

#[derive(Debug)]
pub struct Class {
    pub name: String,
    pub loc: SrcLoc,
    pub superclass: Option<ClassId>,
    /// Field names, in `Instance::fields` order (the superclass's first).
    pub fields: Vec<String>,
    /// Member functions by name, the class's own; lookup goes up `superclass`.
    pub methods: Vec<(String, FunId)>,
}

#[derive(Debug)]
pub struct Fun {
    pub name: String,
    pub loc: SrcLoc,
    /// The parameters' slots are `0..params`; a member or extension function's receiver is
    /// `Expr::This`, not a slot.
    pub params: u16,
    /// Frame size: parameters and locals.
    pub slots: u16,
    pub body: Expr,
}

#[derive(Debug)]
pub struct Global {
    pub name: String,
    pub loc: SrcLoc,
    pub init: Expr,
}

/// What a call calls.
#[derive(Debug)]
pub enum Callee {
    /// A function of the module, resolved at load.
    Fun(FunId),
    /// A member by name, dispatched on the receiver's run-time class: a method of a module
    /// class, else the allow-list row for that class (`psi`, `stdlib`, `detekt-api`). The loader
    /// admits the name only if every row and module member it can reach agree on its arity.
    Member(String),
    /// A row with no receiver (`listOf`, `Regex`, `Entity.from`, `Finding`).
    Row(RowId),
    /// A value that is a function: a lambda parameter, `it()`.
    Value(Box<Expr>),
}

/// An expression (statements are expressions of value `Unit`).
#[derive(Debug)]
pub struct Expr {
    pub loc: SrcLoc,
    pub kind: ExprKind,
}

#[derive(Debug)]
pub enum ExprKind {
    Null,
    Bool(bool),
    Int(i32),
    Long(i64),
    Char(char),
    Str(String),
    /// A string template: its parts, concatenated with `toString()`.
    Template(Vec<Expr>),
    This,
    Local(Slot),
    SetLocal(Slot, Box<Expr>),
    Field(Box<Expr>, FieldId),
    SetField(Box<Expr>, FieldId, Box<Expr>),
    Global(GlobalId),
    /// A call or property read. `safe`: `?.` (null receiver gives null, arguments unevaluated).
    Call { callee: Callee, receiver: Option<Box<Expr>>, args: Vec<Expr>, safe: bool },
    /// `super.visitX(element)`: the visitor method's default behaviour from here on.
    SuperVisit(VisitMethod, Box<Expr>),
    /// A lambda: its body and the enclosing slots it captures, by reference.
    Lambda { fun: FunId, captures: Vec<Slot> },
    Block(Vec<Expr>),
    If { cond: Box<Expr>, then: Box<Expr>, otherwise: Option<Box<Expr>> },
    /// `when`: the subject (if any) is evaluated once; the first branch whose condition holds.
    When { subject: Option<Box<Expr>>, branches: Vec<(Vec<Expr>, Expr)>, otherwise: Option<Box<Expr>> },
    While { cond: Box<Expr>, body: Box<Expr> },
    For { item: Slot, iterable: Box<Expr>, body: Box<Expr> },
    /// `return` from the function `depth` lambdas out (0: this function or lambda).
    Return { value: Option<Box<Expr>>, depth: u16 },
    Break,
    Continue,
    /// `a && b`, `a || b`, `a ?: b`: the right side only when needed.
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Elvis(Box<Expr>, Box<Expr>),
    Not(Box<Expr>),
    /// `a!!`: stops the rule on null (a `NullPointerException` in detekt fails the run).
    NotNull(Box<Expr>),
    /// `==` / `!=` (structural, `equals`) and `===` / `!==`.
    Eq { left: Box<Expr>, right: Box<Expr>, negated: bool, identity: bool },
    /// `is T` / `!is T` and `as T` / `as? T` against a type the loader resolved.
    Is { value: Box<Expr>, ty: TypeTest, negated: bool },
    As { value: Box<Expr>, ty: TypeTest, safe: bool },
}

/// A type a value is tested against at run time.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum TypeTest {
    /// A PSI class or interface, by simple name (resolved through the view's class table).
    Psi(String),
    /// A module class.
    Class(ClassId),
    /// A stdlib kind, as `Value::kind` names it (`String`, `List`, …).
    Kind(&'static str),
    /// Nullable or `Any`: every value passes.
    Any,
}
