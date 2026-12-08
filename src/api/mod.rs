//! Rules shaped like the ones a project already has: a lint `Detector` (`api::lint`) and a detekt
//! `Rule` (`api::detekt`), so that porting one is a translation rather than a redesign.
//!
//! Both are layers over dittomark's own rule interfaces (`rules::LintCheck`, `rules::KtRule`):
//! `api::lint::detector(d)` and `api::detekt::rule(r)` turn one into a check or rule like the
//! built-in ones, which runs in the same single pass, honours `@Suppress` / `@SuppressLint` /
//! `tools:ignore`, the baseline and the configuration, and works in a Rust rule crate
//! (`cli::run_with`) and in a plugin (`export_plugin!`) alike.
//!
//! The Kotlin hooks of both run in the second pass, where names and types are resolved, so their
//! contexts can answer the questions custom rules ask: does this call resolve to
//! `pkg.Class.method`? is this class a subtype of `X`? which annotations does this declaration
//! carry? Every answer is three-valued, as everywhere in dittomark: `Some(true)`, `Some(false)`,
//! or `None` when the resolver cannot tell (a library that is not on the classpath, an overload
//! it does not choose between). A rule reports on `Some(true)` only, and on unknown says nothing.
//!
//! See `docs/CUSTOM-RULES.md`, section 5, for side-by-side translations.

pub mod detekt;
pub mod ktlint;
pub mod lint;

use crate::kotlin::{KtFile, K};
use crate::rules::Sink;
use crate::sem::{ty, Sem, SigKind};

/// What a call resolved to: a function, a constructor or a property accessor, and where it is
/// declared. lint's `PsiMethod` as its detectors use it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Method {
    /// The function's name (`makeText`); for a constructor, the class's simple name.
    pub name: String,
    /// The class (or object, or companion object) it is a member of, qualified
    /// (`android.widget.Toast`, `com.example.Repo.Companion`); for a top-level function, its
    /// package (`androidx.compose.material3`).
    pub owner: String,
    /// Whether it is a member of `owner` (else a top-level function of the package `owner`).
    pub member: bool,
    pub kind: MethodKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MethodKind {
    Function,
    Constructor,
    /// A property called as a function (`val onClick: () -> Unit` called as `onClick()`).
    Property,
}

impl Method {
    /// The qualified name: `android.widget.Toast.makeText`, `androidx.compose.material3.Button`;
    /// for a constructor, the class's (`android.app.AlertDialog.Builder`).
    pub fn fq(&self) -> String {
        match self.kind {
            MethodKind::Constructor => self.owner.clone(),
            _ if self.owner.is_empty() => self.name.clone(),
            _ => format!("{}.{}", self.owner, self.name),
        }
    }

    /// The class it is a member of (`PsiMethod.containingClass`); `None` for a top-level function.
    /// lint sees a top-level function as a member of its file's facade class (`ButtonKt`), which
    /// dittomark does not name: compare `package()` and `name` instead.
    pub fn containing_class(&self) -> Option<&str> {
        self.member.then_some(self.owner.as_str())
    }

    /// The package of a top-level function; `None` for a member.
    pub fn package(&self) -> Option<&str> {
        (!self.member).then_some(self.owner.as_str())
    }

    /// lint's `evaluator.isMemberInClass(method, fq)`: a member declared in that very class (not
    /// in a subclass, not inherited into one).
    pub fn is_member_in_class(&self, class: &str) -> bool {
        self.member && self.owner == class
    }
}

/// What the type queries are answered from. In a Rust rule crate, the resolver itself; in a
/// plugin, dittomark across the plugin interface. Not for rules to implement.
#[doc(hidden)]
pub trait Resolver {
    /// The declarations a call node can mean. `None`: unknown.
    fn callees(&mut self, call: u32) -> Option<Vec<Method>>;
    /// The qualified names of a class-like node's supertypes (itself first), and whether that is
    /// all of them. `None`: unknown.
    fn supertypes(&mut self, class: u32) -> Option<(Vec<String>, bool)>;
    /// The same, for a class named by its qualified name.
    fn supertypes_of(&mut self, fq: &str) -> Option<(Vec<String>, bool)>;
    /// The qualified name of an annotation entry's class. `None`: unknown.
    fn annotation(&mut self, entry: u32) -> Option<String>;
}

/// The resolver of the second pass, as a `Resolver`.
pub(crate) struct SemResolver<'s, 'a> {
    pub sem: &'s mut Sem<'a>,
}

fn method_of(sig: &crate::sem::Sig) -> Method {
    let kind = match sig.kind {
        SigKind::Fun => MethodKind::Function,
        SigKind::Ctor => MethodKind::Constructor,
        SigKind::Prop => MethodKind::Property,
    };
    let name = if kind == MethodKind::Constructor { sig.owner.rsplit('.').next().unwrap_or(&sig.owner).to_string() } else { sig.name.to_string() };
    Method { name, owner: sig.owner.to_string(), member: sig.member || kind == MethodKind::Constructor, kind }
}

fn lin_names(sem: &mut Sem, fq: &str) -> (Vec<String>, bool) {
    let known = sem.class(fq).is_some();
    let lin = sem.lin(fq);
    let names = lin.items.iter().filter_map(|t| ty::fq_of(t).map(str::to_string)).collect();
    (names, known && lin.complete)
}

impl Resolver for SemResolver<'_, '_> {
    fn callees(&mut self, call: u32) -> Option<Vec<Method>> {
        let callees = crate::rules::lint::types::callees_of(self.sem, call).ok()?;
        Some(callees.iter().map(|c| method_of(&c.sig)).collect())
    }

    fn supertypes(&mut self, class: u32) -> Option<(Vec<String>, bool)> {
        if let Some(fq) = self.sem.class_fq_of_node(class) {
            return Some(lin_names(self.sem, &fq));
        }
        // A local or anonymous class: its own supertypes, as written, and theirs.
        let (direct, mut complete) = self.sem.node_supers(class);
        let mut out = Vec::new();
        for t in direct {
            let Some(fq) = ty::fq_of(&t) else {
                complete = false;
                continue;
            };
            let (names, c) = lin_names(self.sem, fq);
            complete &= c;
            for n in names {
                if !out.contains(&n) {
                    out.push(n);
                }
            }
        }
        Some((out, complete))
    }

    fn supertypes_of(&mut self, fq: &str) -> Option<(Vec<String>, bool)> {
        Some(lin_names(self.sem, fq))
    }

    fn annotation(&mut self, entry: u32) -> Option<String> {
        let f = self.sem.f;
        let tref = f.tree.child(entry, K::TypeReference)?;
        let t = self.sem.type_of_ref(tref);
        ty::fq_of(&t).map(str::to_string)
    }
}

/// The type queries both contexts offer, over a `Resolver`.
pub(crate) struct Types<'r> {
    pub r: &'r mut dyn Resolver,
}

impl Types<'_> {
    pub fn resolve(&mut self, call: u32) -> Option<Method> {
        let callees = self.r.callees(call)?;
        let first = callees.first()?.clone();
        callees.iter().all(|m| *m == first).then_some(first)
    }

    pub fn resolves_to(&mut self, call: u32, fq: &str) -> Option<bool> {
        let callees = self.r.callees(call)?;
        let hits = callees.iter().filter(|m| m.fq() == fq).count();
        if hits == callees.len() && hits > 0 {
            Some(true)
        } else if hits == 0 && !callees.is_empty() {
            Some(false)
        } else {
            None
        }
    }

    pub fn is_subtype_of(&mut self, class: u32, sup: &str) -> Option<bool> {
        let (names, complete) = self.r.supertypes(class)?;
        decide_subtype(&names, complete, sup)
    }

    pub fn class_is_subtype_of(&mut self, fq: &str, sup: &str) -> Option<bool> {
        let (names, complete) = self.r.supertypes_of(fq)?;
        decide_subtype(&names, complete, sup)
    }

    pub fn annotations(&mut self, f: &KtFile, decl: u32) -> Option<Vec<String>> {
        let entries: Vec<u32> = f.annotations(decl).collect();
        entries.into_iter().map(|e| self.r.annotation(e)).collect()
    }

    pub fn has_annotation(&mut self, f: &KtFile, decl: u32, fq: &str) -> Option<bool> {
        let entries: Vec<u32> = f.annotations(decl).collect();
        let mut unknown = false;
        for e in entries {
            match self.r.annotation(e) {
                Some(a) if a == fq => return Some(true),
                Some(_) => {}
                None => unknown = true,
            }
        }
        if unknown {
            None
        } else {
            Some(false)
        }
    }
}

fn decide_subtype(names: &[String], complete: bool, sup: &str) -> Option<bool> {
    if names.iter().any(|n| n == sup) {
        Some(true)
    } else if complete {
        Some(false)
    } else {
        None
    }
}

/// A rule or check of this module that runs on any `Resolver`: what lets a plugin run it with
/// dittomark answering the type queries across the plugin interface. Not for rules to implement.
#[doc(hidden)]
pub trait Portable: Send + Sync {
    /// The node kinds `run` is called for.
    fn portable_kinds(&self) -> &'static [K];
    fn run(&self, f: &KtFile, n: u32, types: &mut dyn Resolver, out: &mut Sink);
}

/// The qualified name of the class-like node a member is declared in, as a node: the class or
/// object whose body holds `n`.
pub fn enclosing_class(f: &KtFile, n: u32) -> Option<u32> {
    f.tree.ancestor(n, &[K::Class, K::ObjectDeclaration])
}
