//! Run-time values.
//!
//! **Frozen interface (E0).** Owner: P-eval. P-stdlib, P-psi and P-detekt construct and read
//! values; a new kind of library object is a [`HostValue`] of the package's own (`Value::Host`),
//! never a new variant.
//!
//! Values live on one worker thread, for one rule instance on one file (`Rc`, `RefCell`: nothing
//! here is `Send`); the `Program` they refer to is shared. There is no static type inference (the
//! reduction of the chosen design): a value carries its class at run time (`Host::class_of`),
//! a PSI element its PSI class through the view, and that is what `is`, `as`, `when (x) { is T
//! -> }`, reified type arguments and member dispatch test. Admission refuses wherever Kotlin's
//! static dispatch could differ.
//!
//! Strings are UTF-16 by meaning ([`KStr`]): `length`, indices, `substring`, `Char` and PSI
//! offsets count UTF-16 units, as on the JVM.

use super::allow::RowId;
use super::ir::{ClassId, ClassRef, FunId, LoopId, Sym, Ty};
use super::psi::{ElementType, PsiId};
use super::spec::Stop;
use std::any::Any;
use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;

/// A Kotlin string: UTF-16 by meaning (`length`, `[i]`, `substring`, `indexOf` count UTF-16
/// units), stored as UTF-8 when it is valid UTF-8 (nearly always) and as UTF-16 when it holds a
/// lone surrogate. Cheap to clone.
#[derive(Clone)]
pub struct KStr(Rc<Repr>);

enum Repr {
    /// Valid UTF-8 and how many UTF-16 units it has.
    Utf8 { s: Box<str>, units: u32 },
    /// Holds a lone surrogate.
    Utf16(Box<[u16]>),
}

impl KStr {
    pub fn new(s: &str) -> KStr {
        let units = s.encode_utf16().count() as u32;
        KStr(Rc::new(Repr::Utf8 { s: s.into(), units }))
    }

    /// From UTF-16 units; stored as UTF-8 when they are valid UTF-16.
    pub fn from_units(u: &[u16]) -> KStr {
        match String::from_utf16(u) {
            Ok(s) => KStr::new(&s),
            Err(_) => KStr(Rc::new(Repr::Utf16(u.into()))),
        }
    }

    /// `length`.
    pub fn len(&self) -> u32 {
        match &*self.0 {
            Repr::Utf8 { units, .. } => *units,
            Repr::Utf16(u) => u.len() as u32,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// The text, when it is valid UTF-8 (no lone surrogate).
    pub fn as_str(&self) -> Option<&str> {
        match &*self.0 {
            Repr::Utf8 { s, .. } => Some(s),
            Repr::Utf16(_) => None,
        }
    }

    /// Whether every unit is ASCII: then UTF-16 indices are byte indices.
    pub fn is_ascii(&self) -> bool {
        match &*self.0 {
            Repr::Utf8 { s, units } => s.len() as u32 == *units && s.is_ascii(),
            Repr::Utf16(_) => false,
        }
    }

    /// The UTF-16 units.
    pub fn units(&self) -> Cow<'_, [u16]> {
        match &*self.0 {
            Repr::Utf8 { s, .. } => Cow::Owned(s.encode_utf16().collect()),
            Repr::Utf16(u) => Cow::Borrowed(u),
        }
    }

    /// `this[i]`, a UTF-16 unit.
    pub fn unit_at(&self, i: u32) -> Option<u16> {
        match &*self.0 {
            Repr::Utf8 { s, .. } if self.is_ascii() => s.as_bytes().get(i as usize).map(|&b| b as u16),
            _ => self.units().get(i as usize).copied(),
        }
    }

    /// `substring(start, end)` in UTF-16 units; `None` when out of range (the caller stops with
    /// `StringIndexOutOfBoundsException`).
    pub fn substring(&self, start: u32, end: u32) -> Option<KStr> {
        if start > end || end > self.len() {
            return None;
        }
        if let (Some(s), true) = (self.as_str(), self.is_ascii()) {
            return Some(KStr::new(&s[start as usize..end as usize]));
        }
        Some(KStr::from_units(&self.units()[start as usize..end as usize]))
    }

    /// The text, a lone surrogate as U+FFFD (for messages; never for comparisons).
    pub fn to_string_lossy(&self) -> String {
        match &*self.0 {
            Repr::Utf8 { s, .. } => s.to_string(),
            Repr::Utf16(u) => String::from_utf16_lossy(u),
        }
    }

    /// `this + other`.
    pub fn concat(&self, other: &KStr) -> KStr {
        match (self.as_str(), other.as_str()) {
            (Some(a), Some(b)) => {
                let mut s = String::with_capacity(a.len() + b.len());
                s.push_str(a);
                s.push_str(b);
                KStr::new(&s)
            }
            _ => {
                let mut u = self.units().into_owned();
                u.extend_from_slice(&other.units());
                KStr::from_units(&u)
            }
        }
    }
}

impl PartialEq for KStr {
    fn eq(&self, other: &KStr) -> bool {
        match (self.as_str(), other.as_str()) {
            (Some(a), Some(b)) => a == b,
            _ => self.units() == other.units(),
        }
    }
}

impl Eq for KStr {}

impl PartialOrd for KStr {
    fn partial_cmp(&self, other: &KStr) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// `String.compareTo`: UTF-16 unit order (which differs from UTF-8 byte order only between
/// supplementary characters and U+E000..U+FFFF).
impl Ord for KStr {
    fn cmp(&self, other: &KStr) -> std::cmp::Ordering {
        if let (Some(a), Some(b)) = (self.as_str(), other.as_str()) {
            if a.is_ascii() && b.is_ascii() {
                return a.cmp(b);
            }
        }
        self.units().cmp(&other.units())
    }
}

impl std::hash::Hash for KStr {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        self.units().hash(h)
    }
}

impl std::fmt::Debug for KStr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.to_string_lossy())
    }
}

/// `java.lang.String.hashCode`: what hash-ordered collections iterate by.
pub fn java_string_hash(s: &KStr) -> i32 {
    s.units().iter().fold(0i32, |h, &u| h.wrapping_mul(31).wrapping_add(u as i32))
}

/// A run-time value.
#[derive(Clone)]
pub enum Value {
    Unit,
    Null,
    Bool(bool),
    Int(i32),
    Long(i64),
    Double(f64),
    /// A UTF-16 unit.
    Char(u16),
    Str(KStr),
    /// A PSI element of the file being checked (node of `PsiView`). `==` is identity.
    Psi(PsiId),
    /// An `IElementType` (`KtTokens.*`, `KtNodeTypes.*`, an element's `node.elementType`).
    ElementType(ElementType),
    /// A class as a value: `KtClass::class.java` (`PsiTreeUtil.getParentOfType(e, C)`), the
    /// result of `X::class` (only `simpleName` / `java` are admitted on it).
    Class(ClassRef),
    /// An instance of a module class (objects, companions, enum entries and data classes too).
    Obj(Rc<Obj>),
    List(Rc<RefCell<ListVal>>),
    Set(Rc<RefCell<SetVal>>),
    Map(Rc<RefCell<MapVal>>),
    Pair(Rc<(Value, Value)>),
    Triple(Rc<(Value, Value, Value)>),
    /// `a..b`, `a until b`, `downTo`/`step` (Int only).
    Range(IntRange),
    Seq(Rc<SeqVal>),
    Fun(Rc<FunVal>),
    /// A library object a package defines (detekt's `Entity`, `FqName`, `Regex`, ...).
    Host(Rc<dyn HostValue>),
}

/// Shallow: primitives and strings print their value, everything else its kind (no cycles).
impl std::fmt::Debug for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Unit => f.write_str("Unit"),
            Value::Null => f.write_str("null"),
            Value::Bool(b) => write!(f, "{b}"),
            Value::Int(i) => write!(f, "{i}"),
            Value::Long(l) => write!(f, "{l}L"),
            Value::Double(d) => write!(f, "{d:?}"),
            Value::Char(c) => write!(f, "Char({c})"),
            Value::Str(s) => write!(f, "{:?}", s.to_string_lossy()),
            Value::Psi(id) => write!(f, "Psi({id})"),
            Value::ElementType(t) => write!(f, "ElementType({})", t.0),
            Value::Class(c) => write!(f, "Class({c:?})"),
            Value::Obj(_) => f.write_str("Obj"),
            Value::List(l) => write!(f, "List(len {})", l.borrow().items.len()),
            Value::Set(s) => write!(f, "Set(len {})", s.borrow().items.len()),
            Value::Map(m) => write!(f, "Map(len {})", m.borrow().keys.len()),
            Value::Pair(_) => f.write_str("Pair"),
            Value::Triple(_) => f.write_str("Triple"),
            Value::Range(_) => f.write_str("Range"),
            Value::Seq(_) => f.write_str("Seq"),
            Value::Fun(_) => f.write_str("Fun"),
            Value::Host(_) => f.write_str("Host"),
        }
    }
}

/// A module class instance.
pub struct Obj {
    pub class: ClassId,
    /// Backing fields, by `Class::fields` index (the class's own and its project superclasses').
    pub fields: RefCell<Vec<Value>>,
    /// The host part of an instance whose superclass is a host class (a detekt `Rule`'s config,
    /// description and findings), created by that host class's constructor row.
    pub base: RefCell<Option<Rc<dyn HostValue>>>,
    /// An enum entry's ordinal.
    pub ordinal: Option<u32>,
}

#[derive(Clone, Debug, Default)]
pub struct ListVal {
    pub items: Vec<Value>,
    /// `listOf`, `emptyList`, `toList` results: Kotlin's read-only view (writes are refused by
    /// admission; a write reaching one at run time is `UnsupportedOperationException`).
    pub read_only: bool,
}

/// An insertion-ordered set (`LinkedHashSet`: `setOf`, `mutableSetOf`, `toSet`).
#[derive(Clone, Debug, Default)]
pub struct SetVal {
    pub items: Vec<Value>,
    /// Hashes (`Ctx::hash`) of `items`, same order, for lookups.
    pub hashes: Vec<u64>,
    pub read_only: bool,
}

/// An insertion-ordered map (`LinkedHashMap`: `mapOf`, `mutableMapOf`, `associate`, `groupBy`).
#[derive(Clone, Debug, Default)]
pub struct MapVal {
    pub keys: Vec<Value>,
    pub values: Vec<Value>,
    pub hashes: Vec<u64>,
    pub read_only: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IntRange {
    pub first: i32,
    pub last: i32,
    pub step: i32,
}

/// A lazy sequence: a source and the operations over it, pulled one element at a time (so that
/// `generateSequence(x) { it.parent }.takeWhile { ... }` ends, and exceptions happen where
/// Kotlin's would).
pub struct SeqVal {
    pub source: SeqSource,
    pub ops: Vec<SeqOp>,
}

pub enum SeqSource {
    /// `asSequence()` over a snapshot of a collection's elements.
    Of(Vec<Value>),
    /// `generateSequence(seed) { next }`.
    Generate { seed: Value, next: Value },
    /// PSI `parents` / `parentsWithSelf`.
    Parents { from: PsiId, with_self: bool },
    /// `lineSequence()`, `splitToSequence()` and others a package computes eagerly.
    Values(Vec<Value>),
}

pub enum SeqOp {
    Map(Value),
    MapNotNull(Value),
    Filter(Value),
    FilterNot(Value),
    FilterIsInstance(Ty),
    FlatMap(Value),
    TakeWhile(Value),
    DropWhile(Value),
    Take(u32),
    Drop(u32),
    WithIndex,
    Distinct,
}

/// A function value.
pub enum FunVal {
    /// A lambda, anonymous function, local function or `::f`, with its environment.
    Closure(Closure),
    /// A builtin (`String::isBlank`, `::listOf`), with its bound receiver if any.
    Builtin { id: RowId, bound: Option<Value> },
    /// A member by name on a bound receiver (`this::check`) or on its first argument
    /// (`KtElement::getText`).
    Member { name: Sym, bound: Option<Value> },
    /// `::RuleA`.
    Ctor(ClassId),
}

pub struct Closure {
    pub fun: FunId,
    pub env: Env,
}

/// A frame: a function call's slots, its receivers, and the frame it is nested in (for lambdas
/// and local functions, which see and may write the enclosing function's locals).
pub type Env = Rc<Frame>;

pub struct Frame {
    pub slots: RefCell<Vec<Value>>,
    /// `RecvSlot::Dispatch`, `RecvSlot::Extension`.
    pub this: [Option<Value>; 2],
    pub parent: Option<Env>,
    /// Identifies the frame for non-local `return`, `break` and `continue`.
    pub id: u32,
    pub fun: Option<FunId>,
}

/// A library object of a package's own: detekt API values (P-detekt), compiler helper values
/// (`FqName`, `Name`, `ImportPath`, `TextRange`: P-psi), regular expressions and string builders
/// (P-stdlib).
pub trait HostValue: Any {
    /// Its class, for `is`, `as` and member lookup in the builtin table.
    fn class(&self) -> ClassRef;
    fn as_any(&self) -> &dyn Any;
    /// `equals`: `None` for identity (the default), `Some` for value types (`FqName`, `Name`,
    /// `RuleSetId`, `RuleName`, `TextRange`, ...).
    fn host_eq(&self, _other: &dyn HostValue) -> Option<bool> {
        None
    }
    /// `hashCode`, consistent with `host_eq`; `None` for identity.
    fn host_hash(&self) -> Option<u64> {
        None
    }
    /// `toString()`, when it is defined exactly; `None` stops the rule (`Unsupported`).
    fn to_kstring(&self) -> Option<KStr> {
        None
    }
}

/// How evaluation leaves an expression other than with a value.
pub enum Unwind {
    /// A runtime stop: the rule's findings for the whole run are dropped.
    Stop(Box<Stop>),
    /// `return` to the frame with this id (non-local out of lambdas included).
    Return { frame: u32, value: Value },
    Break { frame: u32, id: LoopId },
    Continue { frame: u32, id: LoopId },
}

impl From<Stop> for Unwind {
    fn from(s: Stop) -> Unwind {
        Unwind::Stop(Box::new(s))
    }
}

/// What evaluation and builtins return. Builtins that call back into the evaluator
/// (`forEach { ... return }`) pass every `Unwind` through unchanged.
pub type Res<T> = Result<T, Unwind>;

impl Value {
    pub fn str(s: &str) -> Value {
        Value::Str(KStr::new(s))
    }

    pub fn is_null(&self) -> bool {
        matches!(self, Value::Null)
    }

    /// A new read-only list.
    pub fn list(items: Vec<Value>) -> Value {
        Value::List(Rc::new(RefCell::new(ListVal { items, read_only: true })))
    }

    /// A new mutable list.
    pub fn mutable_list(items: Vec<Value>) -> Value {
        Value::List(Rc::new(RefCell::new(ListVal { items, read_only: false })))
    }

    /// Identity (`===`) for reference values, value equality for primitives and strings.
    pub fn same(&self, other: &Value) -> bool {
        match (self, other) {
            (Value::Unit, Value::Unit) | (Value::Null, Value::Null) => true,
            (Value::Bool(a), Value::Bool(b)) => a == b,
            (Value::Int(a), Value::Int(b)) => a == b,
            (Value::Long(a), Value::Long(b)) => a == b,
            (Value::Double(a), Value::Double(b)) => a.to_bits() == b.to_bits(),
            (Value::Char(a), Value::Char(b)) => a == b,
            (Value::Str(a), Value::Str(b)) => a == b,
            (Value::Psi(a), Value::Psi(b)) => a == b,
            (Value::ElementType(a), Value::ElementType(b)) => a == b,
            (Value::Class(a), Value::Class(b)) => a == b,
            (Value::Obj(a), Value::Obj(b)) => Rc::ptr_eq(a, b),
            (Value::List(a), Value::List(b)) => Rc::ptr_eq(a, b),
            (Value::Set(a), Value::Set(b)) => Rc::ptr_eq(a, b),
            (Value::Map(a), Value::Map(b)) => Rc::ptr_eq(a, b),
            (Value::Pair(a), Value::Pair(b)) => Rc::ptr_eq(a, b),
            (Value::Triple(a), Value::Triple(b)) => Rc::ptr_eq(a, b),
            (Value::Range(a), Value::Range(b)) => a == b,
            (Value::Seq(a), Value::Seq(b)) => Rc::ptr_eq(a, b),
            (Value::Fun(a), Value::Fun(b)) => Rc::ptr_eq(a, b),
            (Value::Host(a), Value::Host(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strings_count_utf16_units() {
        let s = KStr::new("a\u{e9}\u{1F600}b");
        assert_eq!(s.len(), 5);
        assert!(!s.is_ascii());
        assert_eq!(s.unit_at(0), Some(b'a' as u16));
        assert_eq!(s.unit_at(1), Some(0xE9));
        assert_eq!(s.unit_at(2), Some(0xD83D));
        assert_eq!(s.unit_at(9), None);
        assert_eq!(s.substring(1, 2).unwrap().as_str(), Some("\u{e9}"));
        // Half of a surrogate pair is a lone surrogate: kept as UTF-16.
        let half = s.substring(2, 3).unwrap();
        assert_eq!(half.len(), 1);
        assert_eq!(half.as_str(), None);
        assert_eq!(half.concat(&s.substring(3, 4).unwrap()).as_str(), Some("\u{1F600}"));
        assert_eq!(s.substring(3, 2), None);
        assert_eq!(s.substring(0, 6), None);
    }

    #[test]
    fn ascii_strings_take_the_fast_path_and_agree() {
        let s = KStr::new("hello");
        assert!(s.is_ascii());
        assert_eq!(s.substring(1, 3).unwrap().as_str(), Some("el"));
        assert_eq!(s, KStr::from_units(&"hello".encode_utf16().collect::<Vec<_>>()));
        assert_eq!(s.concat(&KStr::new("!")).as_str(), Some("hello!"));
    }

    #[test]
    fn string_order_is_utf16_order() {
        // U+FF5E sorts after U+1F600 in UTF-8 bytes but before it in UTF-16 units.
        let a = KStr::new("\u{FF5E}");
        let b = KStr::new("\u{1F600}");
        assert!(a.as_str().unwrap() < b.as_str().unwrap());
        assert!(a > b);
        assert!(KStr::new("abc") < KStr::new("abd"));
    }

    #[test]
    fn java_hash_of_strings() {
        assert_eq!(java_string_hash(&KStr::new("")), 0);
        assert_eq!(java_string_hash(&KStr::new("a")), 97);
        assert_eq!(java_string_hash(&KStr::new("hello")), 99162322);
    }

    #[test]
    fn identity_and_value_sameness() {
        let l = Value::list(vec![Value::Int(1)]);
        assert!(l.same(&l.clone()));
        assert!(!l.same(&Value::list(vec![Value::Int(1)])));
        assert!(Value::str("x").same(&Value::str("x")));
        assert!(Value::Psi(3).same(&Value::Psi(3)));
        assert!(!Value::Int(1).same(&Value::Long(1)));
    }
}
