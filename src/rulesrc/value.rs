//! Values of the evaluator.
//!
//! **Frozen interface (WP01); nothing evaluates in v0.2.4.**
//!
//! There is no static type inference (the reduction of the chosen design): a value carries what
//! it is at run time, a PSI node its class through the view, and the loader refuses a rule
//! wherever Kotlin's static dispatch could differ from dynamic dispatch (an overload chosen by a
//! declared type, an extension shadowed by a member).
//!
//! A rule instance lives for one file on one thread (detekt makes a fresh instance per file:
//! `tools/rulesrc/PROBE-FINDINGS.md`, section 5), so values are `Rc`, not `Arc`, and mutable
//! collections are `RefCell`s.

use super::ir::{ClassId, FunId};
use super::psi::{PsiClass, PsiNode};
use std::cell::RefCell;
use std::rc::Rc;

/// A run-time value.
#[derive(Clone, Debug)]
pub enum Value {
    Null,
    Unit,
    Bool(bool),
    /// Kotlin `Int`. Arithmetic wraps as on the JVM.
    Int(i32),
    Long(i64),
    Double(f64),
    Char(char),
    /// Kotlin `String`. Indices and lengths rules see are UTF-16 code units; the stdlib rows
    /// convert.
    Str(Rc<str>),
    /// `List`, `MutableList`, an array, and (where the loader proved laziness cannot be
    /// observed) a `Sequence`.
    List(Rc<RefCell<Vec<Value>>>),
    /// `Set` / `MutableSet`, in insertion order (`LinkedHashSet`, what `setOf` and `toSet` make).
    Set(Rc<RefCell<Vec<Value>>>),
    /// `Map` / `MutableMap`, in insertion order.
    Map(Rc<RefCell<Vec<(Value, Value)>>>),
    Pair(Rc<(Value, Value)>),
    /// A PSI element of the file being visited.
    Psi(PsiNode),
    /// A PSI class as a value: `KtClass::class.java`, the `T` of `getParentOfType<T>()`.
    PsiType(PsiClass),
    /// A token or element type constant (`KtTokens.EQEQ`), by its name.
    Token(&'static str),
    Regex(Rc<crate::regex::Regex>),
    /// A lambda or function reference with what it captured.
    Closure(Rc<Closure>),
    /// An instance of a class of the rule module (the rule itself, a helper, a data class).
    Object(Rc<Instance>),
    /// A value of the detekt API or the stdlib that only rows produce and consume (`Entity`,
    /// `Finding`, `Location`, `IntRange`): a tag and its parts.
    Opaque(Rc<(&'static str, Vec<Value>)>),
}

/// A lambda: its function and the values of the variables it closes over.
#[derive(Debug)]
pub struct Closure {
    pub fun: FunId,
    pub captured: Vec<Rc<RefCell<Value>>>,
    /// `this` inside the lambda, if it was made inside a member.
    pub receiver: Option<Value>,
}

/// An object of a module class: its class and its fields, in the class's field order.
#[derive(Debug)]
pub struct Instance {
    pub class: ClassId,
    pub fields: RefCell<Vec<Value>>,
}

impl Value {
    /// The kind's name, for messages and for the stdlib rows' receiver test.
    pub fn kind(&self) -> &'static str {
        match self {
            Value::Null => "null",
            Value::Unit => "Unit",
            Value::Bool(_) => "Boolean",
            Value::Int(_) => "Int",
            Value::Long(_) => "Long",
            Value::Double(_) => "Double",
            Value::Char(_) => "Char",
            Value::Str(_) => "String",
            Value::List(_) => "List",
            Value::Set(_) => "Set",
            Value::Map(_) => "Map",
            Value::Pair(_) => "Pair",
            Value::Psi(_) => "PsiElement",
            Value::PsiType(_) => "Class",
            Value::Token(_) => "IElementType",
            Value::Regex(_) => "Regex",
            Value::Closure(_) => "Function",
            Value::Object(_) => "Object",
            Value::Opaque(o) => o.0,
        }
    }
}
