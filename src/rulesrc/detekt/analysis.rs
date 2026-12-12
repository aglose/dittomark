//! The Analysis API subset a 2.x rule that implements `RequiresAnalysisApi` may use: `analyze(element)
//! { … }`, in it `KtDeclarationWithReturnType.returnType` and the type predicates
//! `isBooleanType`, `isStringType`, `isIntType`, `isUnitType`, `isMarkedNullable` and
//! `isClassType(ClassId)`, and the `ClassId` constructors (`ClassId(FqName, Name)`,
//! `ClassId.topLevel`, `ClassId.fromString`). Proven by the typed probe (`tools/rulesrc/probe/typed2`,
//! `PROBE-FINDINGS.md` section 11). Every other member of the session is refused by lowering
//! (`ka_names.rs`).
//!
//! The session's rows are member extensions of `KaSession` (`Row::implicit`): lowering binds them
//! statically where a session is an implicit receiver, and nothing else sees them. The type is
//! `types::KaTy`; a question greenlight cannot answer for certain stops `TypeUnknown`, which
//! `run.rs` turns into reporting nothing for the node (or the file).

use super::ka_names::KA_SESSION_NAMES;
use crate::rulesrc::allow::{Args, Arity, Evidence, Gens, Host, HostClass, MemberKind, Owner, Row, RowStatus, Source, Table};
use crate::rulesrc::ir::ClassRef;
use crate::rulesrc::psi::classes as psic;
use crate::rulesrc::spec::{ApiGen, Stop};
use crate::rulesrc::types::{KaTy, TyOrigin};
use crate::rulesrc::value::{HostValue, Unwind, Value};
use std::any::Any;
use std::rc::Rc;

/// The package of `analyze`.
pub const ANALYSIS_PKG: &str = "org.jetbrains.kotlin.analysis.api";

/// Whether `name` is a member or member extension of `KaSession` (or of a component it
/// extends), in alpha.5 or alpha.7.
pub fn is_session_name(name: &str) -> bool {
    KA_SESSION_NAMES.binary_search(&name).is_ok()
}

/// `KaSession`: the receiver of `analyze`'s block. Its id says which session (`Host::session_*`).
pub struct KaSessionVal {
    pub id: u32,
}

impl HostValue for KaSessionVal {
    fn class(&self) -> ClassRef {
        ClassRef::Host(HostClass::KaSession)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// `KaType`: a declaration's type, valid in the session that made it. Not printed, compared or
/// hashed (each stops: what the compiler's classes say there is not modelled).
pub struct KaTypeVal {
    pub session: u32,
    pub ty: KaTy,
}

impl HostValue for KaTypeVal {
    fn class(&self) -> ClassRef {
        ClassRef::Host(HostClass::KaType)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// `ClassId`: a package (dotted, `""` for the root) and a class name relative to it (dotted for a
/// nested class, not validated: `Name.identifier("Map.Entry")` is taken as it is, as the compiler
/// does). Equal by value, as the compiler's data class.
#[derive(Debug, PartialEq, Eq)]
pub struct ClassIdVal {
    pub pkg: String,
    pub rel: String,
}

impl ClassIdVal {
    /// The class's dotted name (`kotlin.Boolean`).
    pub fn dotted(&self) -> String {
        if self.pkg.is_empty() {
            self.rel.clone()
        } else {
            format!("{}.{}", self.pkg, self.rel)
        }
    }

    /// `ClassId.fromString("kotlin/collections/Map.Entry")`.
    pub fn from_string(s: &str) -> ClassIdVal {
        match s.rsplit_once('/') {
            Some((p, r)) => ClassIdVal { pkg: p.replace('/', "."), rel: r.to_string() },
            None => ClassIdVal { pkg: String::new(), rel: s.to_string() },
        }
    }

    /// `ClassId.topLevel(FqName("kotlin.Boolean"))`.
    pub fn top_level(fq: &str) -> ClassIdVal {
        match fq.rsplit_once('.') {
            Some((p, r)) => ClassIdVal { pkg: p.to_string(), rel: r.to_string() },
            None => ClassIdVal { pkg: String::new(), rel: fq.to_string() },
        }
    }

    fn is_boolean(&self) -> bool {
        self.rel == "Boolean" && (self.pkg == "kotlin" || self.pkg == "java.lang")
    }
}

impl HostValue for ClassIdVal {
    fn class(&self) -> ClassRef {
        ClassRef::Host(HostClass::ClassId)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn host_eq(&self, other: &dyn HostValue) -> Option<bool> {
        Some(other.as_any().downcast_ref::<ClassIdVal>().is_some_and(|o| o == self))
    }

    fn host_hash(&self) -> Option<u64> {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for b in self.pkg.bytes().chain([b'/']).chain(self.rel.bytes()) {
            h = (h ^ b as u64).wrapping_mul(0x0100_0000_01b3);
        }
        Some(h)
    }
}

fn bad(h: &dyn Host, what: &str) -> Unwind {
    h.stop(Stop::unsupported(format!("{what} of an argument greenlight does not model")))
}

/// `analyze(element) { … }`: the block with a fresh session as its receiver; the session ends
/// however the block ends.
fn analyze(h: &mut dyn Host, a: Args<'_>) -> Result<Value, Unwind> {
    if !matches!(a.get(0), Some(Value::Psi(_))) {
        return Err(bad(h, "analyze"));
    }
    let id = h.session_enter();
    let r = h.invoke_with_receiver(&a.arg(1), Value::Host(Rc::new(KaSessionVal { id })), &[]);
    h.session_exit(id);
    r
}

/// `KtDeclarationWithReturnType.returnType`.
fn return_type(h: &mut dyn Host, a: Args<'_>) -> Result<Value, Unwind> {
    let Some(session) = h.session_current() else { return Err(h.stop(Stop::unsupported("returnType outside an analysis session"))) };
    let Value::Psi(p) = a.this() else { return Err(bad(h, "returnType")) };
    let Some(ty) = h.return_type(p) else { return Err(h.stop(Stop::unsupported("returnType with no type resolver (a rule run without types)"))) };
    Ok(Value::Host(Rc::new(KaTypeVal { session, ty })))
}

/// `KtDeclaration.returnType`: the deprecated overload, whose body (both pinned releases) casts
/// to `KtDeclarationWithReturnType` and calls the other. A declaration that is not one throws
/// `ClassCastException`, which fails detekt's run: a stop.
fn declaration_return_type(h: &mut dyn Host, a: Args<'_>) -> Result<Value, Unwind> {
    let this = a.this();
    let with = psic::by_name("KtDeclarationWithReturnType").map(ClassRef::Psi);
    let class = h.class_of(&this);
    if !matches!(this, Value::Psi(_)) || !with.is_some_and(|w| h.is_subclass(class, w)) {
        return Err(h.stop(Stop::exception("ClassCastException", format!("returnType of a KtDeclaration: {} cannot be cast to KtDeclarationWithReturnType", h.class_name(class)))));
    }
    return_type(h, a)
}

const PREDICATES: [&str; 6] = ["isBooleanType", "isStringType", "isIntType", "isUnitType", "isMarkedNullable", "isClassType"];

/// The predicates on `KaType` (`data`: the index in `PREDICATES`).
fn predicate(h: &mut dyn Host, a: Args<'_>) -> Result<Value, Unwind> {
    let this = a.this();
    let Some(t) = (match &this {
        Value::Host(v) => v.as_any().downcast_ref::<KaTypeVal>(),
        _ => None,
    }) else {
        return Err(bad(h, PREDICATES[a.data as usize]));
    };
    if !h.session_live(t.session) {
        return Err(h.stop(Stop::unsupported("a KaType used after its analysis session ended")));
    }
    let id = match a.data {
        5 => match a.get(0) {
            Some(Value::Host(v)) => match v.as_any().downcast_ref::<ClassIdVal>() {
                Some(c) => Some(c),
                None => return Err(bad(h, "isClassType")),
            },
            _ => return Err(bad(h, "isClassType")),
        },
        _ => None,
    };
    let unknown = |h: &dyn Host, why: &str| h.stop(Stop::type_unknown(format!("{} of {why}", PREDICATES[a.data as usize])));
    let answer = match &t.ty {
        KaTy::Unknown(why) => return Err(unknown(h, why)),
        // A type parameter type has no class: every class question is false.
        KaTy::Param { nullable } => a.data == 4 && *nullable,
        KaTy::Class { fq, nullable, origin, fun } => {
            let certain = *origin != TyOrigin::Inferred;
            let builtin = |name: &str| **fq == *name;
            match a.data {
                0 => builtin("kotlin.Boolean"),
                1..=3 if *fun => false,
                1 | 2 | 3 if !certain => return Err(unknown(h, "an inferred type")),
                1 => builtin("kotlin.String"),
                2 => builtin("kotlin.Int"),
                3 => builtin("kotlin.Unit"),
                4 if !certain => return Err(unknown(h, "an inferred type")),
                4 => *nullable,
                _ => {
                    let id = id.ok_or_else(|| bad(h, "isClassType"))?;
                    let dotted = id.dotted();
                    if id.is_boolean() {
                        **fq == *dotted
                    } else if !certain {
                        return Err(unknown(h, "an inferred type"));
                    } else if **fq != *dotted {
                        false
                    } else {
                        // The same dotted name: the same class only if the package is the same.
                        match h.package_of(fq) {
                            Some(p) => p == id.pkg,
                            None => return Err(unknown(h, "a class whose package greenlight does not know")),
                        }
                    }
                }
            }
        }
    };
    Ok(Value::Bool(answer))
}

fn name_arg(v: Option<&Value>, fq: bool) -> Option<String> {
    match v {
        Some(Value::Host(h)) => h.as_any().downcast_ref::<crate::rulesrc::psi::names::NameValue>().filter(|n| n.fq == fq).map(|n| n.s.clone()),
        _ => None,
    }
}

fn str_arg(v: Option<&Value>) -> Option<String> {
    match v {
        Some(Value::Str(s)) => s.as_str().map(str::to_string),
        _ => None,
    }
}

/// `ClassId(FqName, Name)` (0), `ClassId.topLevel(FqName)` (1), `ClassId.fromString(String)` (2).
fn class_id(h: &mut dyn Host, a: Args<'_>) -> Result<Value, Unwind> {
    let v = match a.data {
        0 => match (name_arg(a.get(0), true), name_arg(a.get(1), false)) {
            (Some(pkg), Some(rel)) => ClassIdVal { pkg, rel },
            _ => return Err(bad(h, "ClassId(…)")),
        },
        1 => match name_arg(a.get(0), true) {
            Some(fq) => ClassIdVal::top_level(&fq),
            None => return Err(bad(h, "ClassId.topLevel")),
        },
        _ => match str_arg(a.get(0)) {
            Some(s) => ClassIdVal::from_string(&s),
            None => return Err(bad(h, "ClassId.fromString")),
        },
    };
    Ok(Value::Host(Rc::new(v)))
}

fn row(owner: Owner, name: &'static str, kind: MemberKind, arity: u8, f: crate::rulesrc::allow::BuiltinFn, data: u32, doc: &'static str) -> Row {
    Row {
        source: Source::Detekt,
        owner,
        name,
        kind,
        arity: Arity::exactly(arity),
        params: &[],
        extension: false,
        import: None,
        gens: Gens::Only(ApiGen::V2),
        status: RowStatus::Verified,
        evidence: Evidence::Probe,
        inline: false,
        f,
        data,
        doc,
        implicit: None,
    }
}

pub fn register(t: &mut Table) {
    use MemberKind::*;
    let host = |c: HostClass| Owner::Class(ClassRef::Host(c));
    t.add(Row {
        params: &["useSiteElement", "action"],
        import: Some(ANALYSIS_PKG),
        inline: true,
        ..row(Owner::TopLevel(ANALYSIS_PKG), "analyze", Function, 2, analyze, 0, "analyze(element) { … }: the block with an analysis session as its receiver (typed probe); only in a rule that implements RequiresAnalysisApi")
    });
    if let Some(decl) = psic::by_name("KtDeclarationWithReturnType") {
        t.add(Row { implicit: Some(HostClass::KaSession), ..row(Owner::Class(ClassRef::Psi(decl)), "returnType", Property, 0, return_type, 0, "the declared type: written, a literal's, or inferred where greenlight's resolver infers it; any other is unknown (the rule reports nothing for the node)") });
    }
    // After the row above: `implicit_member` takes the first that fits, so a receiver that is
    // statically a `KtDeclarationWithReturnType` binds to it, and only a wider one to this.
    if let Some(decl) = psic::by_name("KtDeclaration") {
        t.add(Row { implicit: Some(HostClass::KaSession), ..row(Owner::Class(ClassRef::Psi(decl)), "returnType", Property, 0, declaration_return_type, 0, "the deprecated KtDeclaration overload: casts to KtDeclarationWithReturnType (javap, both pinned releases), then as that row; any other declaration throws ClassCastException (a stop)") });
    }
    let docs = [
        "kotlin.Boolean (aliases expanded, nullable or not); false for java.lang.Boolean, a platform Boolean!, a type parameter or a function type",
        "kotlin.String; an inferred type is not answered",
        "kotlin.Int; an inferred type is not answered",
        "kotlin.Unit; an inferred type is not answered",
        "`?` written (an alias's kept); an inferred type is not answered",
    ];
    for (i, doc) in docs.into_iter().enumerate() {
        t.add(Row { implicit: Some(HostClass::KaSession), ..row(host(HostClass::KaType), PREDICATES[i], Property, 0, predicate, i as u32, doc) });
    }
    t.add(Row { implicit: Some(HostClass::KaSession), params: &["classId"], ..row(host(HostClass::KaType), "isClassType", Method, 1, predicate, 5, "the type's class is the ClassId's (nullability ignored; a function type's class is kotlin/FunctionN or kotlin/coroutines/SuspendFunctionN); for an inferred type only kotlin/Boolean and java/lang/Boolean are answered") });
    t.add(row(host(HostClass::ClassId), "ClassId", Constructor, 2, class_id, 0, "ClassId(packageFqName, topLevelName): the name is not validated (`Map.Entry` names a nested class)"));
    t.add(row(host(HostClass::ClassId), "topLevel", Static, 1, class_id, 1, "ClassId.topLevel(FqName): split at the last dot"));
    t.add(row(host(HostClass::ClassId), "fromString", Static, 1, class_id, 2, "ClassId.fromString(\"kotlin/Boolean\"): the package before the last `/`"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn class_ids_from_their_three_forms_are_equal() {
        let a = ClassIdVal { pkg: "kotlin".into(), rel: "Boolean".into() };
        assert_eq!(ClassIdVal::top_level("kotlin.Boolean"), a);
        assert_eq!(ClassIdVal::from_string("kotlin/Boolean"), a);
        assert_eq!(ClassIdVal::from_string("kotlin/collections/Map.Entry"), ClassIdVal { pkg: "kotlin.collections".into(), rel: "Map.Entry".into() });
        assert_eq!(ClassIdVal::top_level("Top"), ClassIdVal { pkg: String::new(), rel: "Top".into() });
        assert_eq!(a.host_hash(), ClassIdVal::from_string("kotlin/Boolean").host_hash());
        assert!(a.is_boolean() && ClassIdVal::from_string("java/lang/Boolean").is_boolean());
    }

    #[test]
    fn the_session_names_are_sorted_and_hold_the_supported_rows() {
        assert!(KA_SESSION_NAMES.windows(2).all(|w| w[0] < w[1]));
        for n in ["returnType", "isBooleanType", "isClassType", "isMarkedNullable", "isStringType", "isIntType", "isUnitType", "expressionType", "symbol"] {
            assert!(is_session_name(n), "{n}");
        }
        assert!(!is_session_name("name"));
    }
}
