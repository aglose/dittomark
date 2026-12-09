//! A detekt `Rule`, as greenlight runs it.
//!
//! ```
//! use greenlight::api::detekt::*;
//!
//! static INFO: RuleInfo = RuleInfo::new("team", "NoRunBlocking", "Don't block a thread with runBlocking.");
//!
//! #[derive(Default)]
//! struct NoRunBlocking;
//!
//! impl Rule for NoRunBlocking {
//!     fn info(&self) -> &'static RuleInfo { &INFO }
//!     fn visit_call_expression(&self, cx: &mut RuleContext, call: u32) {
//!         if cx.resolves_to(call, "kotlinx.coroutines.runBlocking") == Some(true) {
//!             cx.report(Finding::new(Entity::from(call), "Don't block a thread with runBlocking."));
//!         }
//!     }
//! }
//!
//! // A rule crate's `main` adds it to every run with `cli::run_with(args, |registry| …)`.
//! greenlight::rules::extend_registry(|registry| registry.kt.push(rule(NoRunBlocking)));
//!
//! // A project to run it on: a scratch one, whose stand-in for kotlinx-coroutines takes the
//! // place of the library a real project's classpath (`greenlight model`) has.
//! let dir = std::env::temp_dir().join(format!("greenlight-doc-detekt-{}", std::process::id()));
//! std::fs::create_dir_all(dir.join("src/kotlinx/coroutines")).unwrap();
//! std::fs::write(dir.join("src/kotlinx/coroutines/Builders.kt"), "package kotlinx.coroutines\n\nfun <T> runBlocking(block: () -> T): T = block()\n").unwrap();
//! std::fs::write(dir.join("src/App.kt"), "import kotlinx.coroutines.runBlocking\n\nfun main() {\n    runBlocking { 1 }\n}\n").unwrap();
//!
//! let mut cfg = greenlight::config::Config::new(dir.clone());
//! cfg.only = vec!["NoRunBlocking".into()];
//! let run = greenlight::engine::Engine::new(cfg).run();
//! let found: Vec<String> = run.findings.iter().map(|f| format!("{}:{}:{} {}", run.files[f.file as usize].rel, f.line, f.col, f.msg)).collect();
//! assert_eq!(found, ["src/App.kt:4:5 Don't block a thread with runBlocking."]);
//! # std::fs::remove_dir_all(&dir).unwrap();
//! ```
//!
//! The rule's id is its `RuleInfo` id, its rule set the `RuleInfo` rule set: options are read from
//! the detekt-style configuration under `<rule set>: <id>:` (`configure`), and there `active`,
//! `excludes` and `includes` work as for detekt's rules. `@Suppress("Id")`, `@Suppress("set:Id")`
//! and `@Suppress("set")` suppress, as in detekt.
//!
//! What detekt has and this does not: the `BindingContext` / Analysis API as such (the type
//! queries below are what there is), `visitElement` over every PSI element, autocorrect, a
//! rule's `Debt`, and `.kts` scripts (the visits run on `.kt` files only).

use super::{Portable, Resolver, SemResolver, Types};
use crate::rules::{KtRule, Origin, RuleMeta, Sink};
use crate::sem::Sem;

pub use super::{ClassProperty, Method, MethodKind, Nullability, ResolvedType};
/// A rule's options, as `configure` reads them (`cfg.int`, `cfg.bool`, `cfg.str`, `cfg.list`).
pub use crate::config::RuleConfig;
pub use crate::kotlin::{KtFile, K};
/// The tree helpers every rule uses (`psi::members`, `psi::value_params`, `psi::is_override`, …).
pub use crate::rules::psi;
pub use crate::rules::Severity;

/// A rule's identity: what detekt 1.x's `Issue(id, severity, description, debt)` and the rule
/// set provider's `ruleSetId` say. Make it a `static`.
pub struct RuleInfo {
    /// The rule as greenlight's engine knows it.
    pub meta: RuleMeta,
    pub description: &'static str,
}

impl RuleInfo {
    /// A rule of `rule_set`, on unless the configuration turns it off, reporting at severity
    /// error (detekt's default).
    pub const fn new(rule_set: &'static str, id: &'static str, description: &'static str) -> RuleInfo {
        RuleInfo { meta: RuleMeta { id, origin: Origin::Custom, set: rule_set, default_active: true, severity: Severity::Error, default_excludes: &[], aliases: &[] }, description }
    }

    /// Off unless the configuration says `active: true` (or `--only` names it).
    pub const fn inactive(self) -> RuleInfo {
        let RuleInfo { meta, description } = self;
        RuleInfo { meta: RuleMeta { default_active: false, ..meta }, description }
    }

    pub const fn severity(self, severity: Severity) -> RuleInfo {
        let RuleInfo { meta, description } = self;
        RuleInfo { meta: RuleMeta { severity, ..meta }, description }
    }

    /// The paths the rule skips unless its configuration's `excludes` says otherwise (globs:
    /// `**/test/**`).
    pub const fn excludes(self, globs: &'static [&'static str]) -> RuleInfo {
        let RuleInfo { meta, description } = self;
        RuleInfo { meta: RuleMeta { default_excludes: globs, ..meta }, description }
    }
}

/// What a finding is about: detekt's `Entity`.
#[derive(Clone, Copy, Debug)]
pub struct Entity {
    node: u32,
    name: bool,
}

impl Entity {
    /// `Entity.from(element)`: at the start of the element (of a declaration, at its doc comment).
    pub fn from(n: u32) -> Entity {
        Entity { node: n, name: false }
    }

    /// `Entity.atName(declaration)`: at its name.
    pub fn at_name(decl: u32) -> Entity {
        Entity { node: decl, name: true }
    }
}

/// detekt's `Finding(entity, message)` (`CodeSmell` in 1.x).
pub struct Finding {
    pub entity: Entity,
    pub message: String,
}

impl Finding {
    pub fn new(entity: Entity, message: impl Into<String>) -> Finding {
        Finding { entity, message: message.into() }
    }
}

/// detekt's `Rule`, as a visitor over the Kotlin tree. Each visit is called once per node of its
/// kind, in source order, whatever the others do: there is no `super.visitX(…)` to call. One
/// instance serves every thread: keep no state per file in `self`.
#[allow(unused_variables)]
pub trait Rule: Send + Sync {
    fn info(&self) -> &'static RuleInfo;
    /// Read the rule's options (`config.valueOrDefault(key, default)` is `cfg.int/bool/str/list`).
    /// Called once, before any file, when the rule is on.
    fn configure(&mut self, cfg: &RuleConfig) {}
    /// Whether this rule also visits Kotlin scripts (`*.kts`, `build.gradle.kts`). Default: `false`.
    fn visits_scripts(&self) -> bool {
        false
    }

    /// `visitKtFile(file)`: once per file; the file is node 0.
    fn visit_kt_file(&self, cx: &mut RuleContext, file: u32) {}
    fn visit_import_directive(&self, cx: &mut RuleContext, import: u32) {}
    /// `visitClass(klass)`: classes, interfaces, enum and annotation classes.
    fn visit_class(&self, cx: &mut RuleContext, class: u32) {}
    /// `visitObjectDeclaration(declaration)`: named and companion objects.
    fn visit_object_declaration(&self, cx: &mut RuleContext, object: u32) {}
    fn visit_primary_constructor(&self, cx: &mut RuleContext, constructor: u32) {}
    fn visit_secondary_constructor(&self, cx: &mut RuleContext, constructor: u32) {}
    /// `visitClassInitializer(initializer)`: an `init { }` block.
    fn visit_class_initializer(&self, cx: &mut RuleContext, initializer: u32) {}
    /// `visitNamedFunction(function)`.
    fn visit_named_function(&self, cx: &mut RuleContext, function: u32) {}
    /// `visitParameter(parameter)`: a function or constructor value parameter.
    fn visit_value_parameter(&self, cx: &mut RuleContext, parameter: u32) {}
    fn visit_property(&self, cx: &mut RuleContext, property: u32) {}
    fn visit_annotation_entry(&self, cx: &mut RuleContext, entry: u32) {}
    /// `visitCallExpression(expression)`: `foo(…)`, also as the selector of `a.foo(…)`.
    fn visit_call_expression(&self, cx: &mut RuleContext, call: u32) {}
    fn visit_dot_qualified_expression(&self, cx: &mut RuleContext, expression: u32) {}
}

/// Where a rule reports, and what the resolver knows: what a detekt rule reaches through
/// `report`, `bindingContext` and the Analysis API.
pub struct RuleContext<'c, 'f> {
    f: &'c KtFile<'f>,
    types: Types<'c>,
    out: &'c mut Sink,
}

impl<'c, 'f> RuleContext<'c, 'f> {
    /// The file: its tree, tokens and text (`f.text(n)`, `f.tree.children(n)`, `f.name(decl)`,
    /// the helpers in `greenlight::rules::psi`).
    pub fn file(&self) -> &'c KtFile<'f> {
        self.f
    }

    /// A node's source text.
    pub fn text(&self, n: u32) -> &'f str {
        self.f.text_str(n)
    }

    /// `report(Finding(entity, message))`.
    pub fn report(&mut self, finding: Finding) {
        let Entity { node, name } = finding.entity;
        if name {
            self.out.name(self.f, node, finding.message);
        } else {
            self.out.at(node, psi::psi_start(self.f, node), finding.message);
        }
    }

    /// The function or constructor a call resolves to, when every candidate is the same
    /// declaration; `None` when unknown.
    pub fn resolve(&mut self, call: u32) -> Option<super::Method> {
        self.types.resolve(call)
    }

    /// Whether a call resolves to `fq` (`pkg.Class.method`, `pkg.topLevelFunction`, or a class
    /// for its constructor): `Some(true)`, `Some(false)`, or `None` when it cannot be told.
    pub fn resolves_to(&mut self, call: u32, fq: &str) -> Option<bool> {
        self.types.resolves_to(call, fq)
    }

    /// Whether a class-like node is `fq` or a subtype of it, directly or not.
    pub fn is_subtype_of(&mut self, class: u32, fq: &str) -> Option<bool> {
        self.types.is_subtype_of(class, fq)
    }

    /// The same, for a class named by its qualified name.
    pub fn class_is_subtype_of(&mut self, class_fq: &str, fq: &str) -> Option<bool> {
        self.types.class_is_subtype_of(class_fq, fq)
    }

    /// The qualified names of the annotations written on a declaration, in source order; `None`
    /// if one cannot be resolved.
    pub fn annotations(&mut self, decl: u32) -> Option<Vec<String>> {
        self.types.annotations(self.f, decl)
    }

    /// Whether a declaration carries the annotation `fq` (written on it, not inherited).
    pub fn has_annotation(&mut self, decl: u32, fq: &str) -> Option<bool> {
        self.types.has_annotation(self.f, decl, fq)
    }

    /// The qualified name of an annotation entry's class.
    pub fn annotation_name(&mut self, entry: u32) -> Option<String> {
        self.types.r.annotation(entry)
    }

    /// The resolved type of an expression node (with smart casts); `None` when unknown.
    pub fn type_of_expr(&mut self, expr: u32) -> Option<ResolvedType> {
        self.types.type_of_expr(expr)
    }

    /// The resolved type of a `TypeReference` node; `None` when unknown.
    pub fn type_of_ref(&mut self, type_ref: u32) -> Option<ResolvedType> {
        self.types.type_of_ref(type_ref)
    }

    /// The resolved receiver type of a call expression (explicit or implicit); `None` when unknown.
    pub fn receiver_type(&mut self, call: u32) -> Option<ResolvedType> {
        self.types.receiver_type(call)
    }

    /// Properties and Java fields declared directly on class `fq`; `None` when `fq` is unknown.
    pub fn class_properties(&mut self, fq: &str) -> Option<Vec<ClassProperty>> {
        self.types.class_properties(fq)
    }

    /// Qualified names of annotations on class `fq`; `None` when the class or an annotation is unknown.
    pub fn class_annotations(&mut self, fq: &str) -> Option<Vec<String>> {
        self.types.class_annotations(fq)
    }

    /// Whether class `fq` carries the annotation `ann_fq`.
    pub fn class_has_annotation(&mut self, fq: &str, ann_fq: &str) -> Option<bool> {
        self.types.class_has_annotation(fq, ann_fq)
    }

    /// Whether `node` is inside a `@Composable` function or composable lambda; `None` when unknown.
    pub fn is_in_composable(&mut self, node: u32) -> Option<bool> {
        self.types.is_in_composable(node)
    }
}

const KINDS: &[K] = &[
    K::File,
    K::ImportDirective,
    K::Class,
    K::ObjectDeclaration,
    K::PrimaryConstructor,
    K::SecondaryConstructor,
    K::ClassInitializer,
    K::Fun,
    K::ValueParameter,
    K::Property,
    K::AnnotationEntry,
    K::Call,
    K::DotQualified,
];

/// A detekt-shaped rule as a rule of greenlight's: add it with `registry.kt.push(rule(r))`.
pub fn rule<R: Rule + 'static>(r: R) -> Box<dyn KtRule> {
    Box::new(RuleAdapter(r))
}

struct RuleAdapter<R>(R);

impl<R: Rule> RuleAdapter<R> {
    fn visit(&self, f: &KtFile, n: u32, r: &mut dyn Resolver, out: &mut Sink) {
        let rule = &self.0;
        let mut cx = RuleContext { f, types: Types { r }, out };
        match f.tree.k(n) {
            K::File => rule.visit_kt_file(&mut cx, n),
            K::ImportDirective => rule.visit_import_directive(&mut cx, n),
            K::Class => rule.visit_class(&mut cx, n),
            K::ObjectDeclaration => rule.visit_object_declaration(&mut cx, n),
            K::PrimaryConstructor => rule.visit_primary_constructor(&mut cx, n),
            K::SecondaryConstructor => rule.visit_secondary_constructor(&mut cx, n),
            K::ClassInitializer => rule.visit_class_initializer(&mut cx, n),
            K::Fun => rule.visit_named_function(&mut cx, n),
            K::ValueParameter => rule.visit_value_parameter(&mut cx, n),
            K::Property => rule.visit_property(&mut cx, n),
            K::AnnotationEntry => rule.visit_annotation_entry(&mut cx, n),
            K::Call => rule.visit_call_expression(&mut cx, n),
            K::DotQualified => rule.visit_dot_qualified_expression(&mut cx, n),
            _ => {}
        }
    }
}

impl<R: Rule> Portable for RuleAdapter<R> {
    fn portable_kinds(&self) -> &'static [K] {
        KINDS
    }

    fn run(&self, f: &KtFile, n: u32, types: &mut dyn Resolver, out: &mut Sink) {
        self.visit(f, n, types, out);
    }
}

impl<R: Rule + 'static> KtRule for RuleAdapter<R> {
    fn meta(&self) -> &'static RuleMeta {
        &self.0.info().meta
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.0.configure(cfg);
    }

    fn sem_kinds(&self) -> &'static [K] {
        KINDS
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        let mut r = SemResolver { sem: cx };
        self.visit(f, n, &mut r, out);
    }

    fn wants_scripts(&self) -> bool {
        self.0.visits_scripts()
    }

    fn portable(&self) -> Option<&dyn Portable> {
        Some(self)
    }
}
