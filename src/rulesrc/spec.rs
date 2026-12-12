//! The rule spec: what the inventory says about a rule module, read from its Kotlin source.
//!
//! **Frozen interface (WP01).** Discovery (`discover`) fills these; the status table, the
//! warnings, the hand-off and `rules --sources` read them; the loader of v0.3.0 (WP08) starts
//! from a [`RuleSpec`] and adds a lowered program or a refusal to it. Add fields; do not change
//! the meaning of one that is there.
//!
//! Nothing here is guessed. A value that cannot be read from the source is `None`, and the field
//! beside it says what was found instead.

use crate::yaml::Yaml;

/// The detekt API a rule or provider is written against, from the package its file imports
/// `Rule` / `RuleSetProvider` from.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub enum ApiGen {
    /// detekt 1.x: `io.gitlab.arturbosch.detekt.api`. The rule id is `Issue`'s first argument.
    V1,
    /// detekt 2.x: `dev.detekt.api`. The rule id is the class name, `ruleName`, or the
    /// provider's map key.
    V2,
}

impl ApiGen {
    /// `1.x` / `2.x`, as `rules --sources` prints it.
    pub fn name(self) -> &'static str {
        match self {
            ApiGen::V1 => "1.x",
            ApiGen::V2 => "2.x",
        }
    }
}

/// A place in a rule module's source: the file relative to the project root (`/` separators),
/// and a 1-based line and column.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct SrcLoc {
    pub file: String,
    pub line: u32,
    pub col: u32,
}

impl std::fmt::Display for SrcLoc {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}", self.file, self.line)
    }
}

/// How a rule's id was read.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IdFrom {
    /// 2.x: the class's simple name (`Rule.ruleName`'s default).
    ClassName,
    /// 2.x: `override val ruleName = RuleName("…")`.
    RuleName,
    /// 2.x: the key of the provider's `mapOf(RuleName("…") to …)`.
    ProviderKey,
    /// 1.x: `Issue(…)`'s id is the class's own name (`javaClass.simpleName`, `this::class…`).
    IssueClassName,
    /// 1.x: `Issue(…)`'s id is a string in the source (a literal, or a constant read through).
    IssueLiteral,
    /// 1.x: `override val ruleId = …`.
    RuleId,
    /// Not read: see `RuleSpec::id_problem`.
    Unknown,
}

impl IdFrom {
    /// As `rules --sources --json` writes it.
    pub fn name(self) -> &'static str {
        match self {
            IdFrom::ClassName => "class-name",
            IdFrom::RuleName => "rule-name",
            IdFrom::ProviderKey => "provider-key",
            IdFrom::IssueClassName => "issue-class-name",
            IdFrom::IssueLiteral => "issue-literal",
            IdFrom::RuleId => "rule-id",
            IdFrom::Unknown => "unknown",
        }
    }
}

/// The default of an option, where the source states one greenlight can read.
#[derive(Clone, PartialEq, Debug)]
pub enum OptionDefault {
    Bool(bool),
    Int(i64),
    Str(String),
    List(Vec<String>),
    /// An expression that is not a constant greenlight reads (`DEFAULTS.map { … }`): its text.
    /// The evaluator of v0.3.0 computes it; the inventory shows it as written.
    Expr(String),
    /// No default in the source (`valueOrNull("key")`).
    None,
}

impl OptionDefault {
    /// The default as a detekt configuration would write it, or the expression's text.
    pub fn show(&self) -> String {
        match self {
            OptionDefault::Bool(b) => b.to_string(),
            OptionDefault::Int(i) => i.to_string(),
            OptionDefault::Str(s) => format!("'{s}'"),
            OptionDefault::List(l) => format!("[{}]", l.iter().map(|s| format!("'{s}'")).collect::<Vec<_>>().join(", ")),
            OptionDefault::Expr(e) => e.clone(),
            OptionDefault::None => "-".to_string(),
        }
    }
}

/// How an option is read in the rule's code.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OptionRead {
    /// `val key: T by config(default)`: the key is the property's name.
    Delegate,
    /// `valueOrDefault("key", default)`.
    ValueOrDefault,
    /// `valueOrNull("key")`.
    ValueOrNull,
}

/// One configuration option of a rule.
#[derive(Clone, PartialEq, Debug)]
pub struct OptionSpec {
    /// The key under the rule in the detekt configuration; `None` when the key is not a string
    /// the inventory reads (then `key_expr` is the expression).
    pub key: Option<String>,
    pub key_expr: String,
    pub default: OptionDefault,
    pub read: OptionRead,
    pub loc: SrcLoc,
}

/// Something in a rule's source that keeps it from running, with the place. In v0.2.4 the
/// inventory knows one kind (type resolution); the loader of v0.3.0 reports every construct
/// outside the allow-list through the same type.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Blocker {
    /// The construct as written: `RequiresAnalysisApi`, `@RequiresTypeResolution`, `bindingContext`.
    pub construct: String,
    /// Why it blocks: `needs type resolution`.
    pub reason: &'static str,
    pub loc: SrcLoc,
}

/// One rule a provider registers.
#[derive(Clone, PartialEq, Debug)]
pub struct RuleSpec {
    /// The rule's id as detekt knows it (configuration key, report `source`, baseline,
    /// `@Suppress`); `None` when it could not be read (`id_problem` says what was found).
    pub id: Option<String>,
    pub id_from: IdFrom,
    pub id_problem: Option<String>,
    /// The rule class's simple name.
    pub class: String,
    pub api: ApiGen,
    /// The class's name in its declaration.
    pub loc: SrcLoc,
    /// The description (`Rule(config, "…")` in 2.x, `Issue`'s in 1.x), where it is a constant.
    pub description: Option<String>,
    /// 1.x: `Issue`'s severity as written (`Defect`, `Style`, …): a category, not a level.
    pub issue_severity: Option<String>,
    /// The options the rule class and its module-local base classes read.
    pub options: Vec<OptionSpec>,
    /// 1.x: `defaultRuleIdAliases` as written in the class; `None` when it is not overridden or
    /// not a constant set. (2.x reads aliases from the configuration only.)
    pub default_aliases: Option<Vec<String>>,
    /// What is already known to keep the rule from running, in source order. Empty does not
    /// mean the rule will run: admission is the loader's (v0.3.0).
    pub blockers: Vec<Blocker>,
}

impl RuleSpec {
    /// The id, or `?ClassName` when it was not read.
    pub fn shown_id(&self) -> String {
        match &self.id {
            Some(id) => id.clone(),
            None => format!("?{}", self.class),
        }
    }
}

/// How detekt finds a provider.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Registration {
    /// Listed in the module's `META-INF/services/<api>.RuleSetProvider`.
    Services,
    /// `@AutoService(RuleSetProvider::class)`: the services file is generated by the build.
    AutoService,
    /// Neither was found in the source tree (a generated file, or a provider detekt never
    /// loads): the inventory lists its rules all the same.
    NotFound,
    /// Listed only in the other API generation's services file (a 2.x provider in
    /// `META-INF/services/io.gitlab.arturbosch.detekt.api.RuleSetProvider`): detekt 2.0.0-alpha.7
    /// does not load it (`tools/rulesrc/PROBE-FINDINGS.md`, section 10). Listed all the same.
    OtherApi,
}

/// One `RuleSetProvider` and the rules it registers, in the provider's order.
#[derive(Clone, PartialEq, Debug)]
pub struct RuleSetSpec {
    /// The rule set id (`ruleSetId`); `None` when it could not be read (`id_problem`).
    pub id: Option<String>,
    pub id_problem: Option<String>,
    /// The provider class's simple name.
    pub provider: String,
    pub api: ApiGen,
    pub loc: SrcLoc,
    pub registration: Registration,
    pub rules: Vec<RuleSpec>,
}

impl RuleSetSpec {
    pub fn shown_id(&self) -> String {
        match &self.id {
            Some(id) => id.clone(),
            None => format!("?{}", self.provider),
        }
    }
}

/// One entry of `[detekt] rule-sources`, read.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct SourceModule {
    /// The directory as configured, relative to the project root.
    pub dir: String,
    /// How many Kotlin files were read.
    pub files: usize,
    pub rule_sets: Vec<RuleSetSpec>,
    /// The module's `config/config.yml` (detekt's defaults for the plugin, merged only with
    /// `build-upon-default-config`): its path and content.
    pub config_yml: Option<(String, Yaml)>,
    /// Concrete rule classes no provider registers (detekt never runs them): class and place.
    pub unregistered: Vec<(String, SrcLoc)>,
    /// What could not be read, for the user: a missing directory, a file with syntax errors.
    pub problems: Vec<String>,
    /// What is worth knowing and is not a problem: a module with no provider, read as helper
    /// code for the other rule sources (`appKODE/detekt-rules-compose`'s `shared/`).
    pub notes: Vec<String>,
}

/// Every rule module of a project.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Inventory {
    pub modules: Vec<SourceModule>,
}

impl Inventory {
    /// Every rule set of every module, in order.
    pub fn rule_sets(&self) -> impl Iterator<Item = &RuleSetSpec> {
        self.modules.iter().flat_map(|m| m.rule_sets.iter())
    }

    /// How many rules the providers register.
    pub fn rule_count(&self) -> usize {
        self.rule_sets().map(|s| s.rules.len()).sum()
    }
}

// ---------------------------------------------------------------------------------------------
// v0.3.0 (E0): what execution adds to the spec. Additive; nothing above changed meaning.
// ---------------------------------------------------------------------------------------------

impl ApiGen {
    pub const ALL: [ApiGen; 2] = [ApiGen::V1, ApiGen::V2];

    /// The detekt API package: `io.gitlab.arturbosch.detekt.api` / `dev.detekt.api`.
    pub fn api_package(self) -> &'static str {
        match self {
            ApiGen::V1 => "io.gitlab.arturbosch.detekt.api",
            ApiGen::V2 => "dev.detekt.api",
        }
    }

    /// The IntelliJ PSI package as rule sources import it: detekt 1.x's CLI embeds a shaded
    /// copy (`org.jetbrains.kotlin.com.intellij.psi`), 2.x the original.
    pub fn intellij_psi_package(self) -> &'static str {
        match self {
            ApiGen::V1 => "org.jetbrains.kotlin.com.intellij.psi",
            ApiGen::V2 => "com.intellij.psi",
        }
    }
}

/// Why a rule is refused: stable ids (`rules --sources --json` writes [`RefusalKind::id`]); the
/// first blocking construct wins. `docs/RULESRC.md`, "Refusals", has the evidence for each.
#[derive(Clone, PartialEq, Eq, Debug, Hash)]
pub enum RefusalKind {
    /// `@RequiresTypeResolution`, `RequiresAnalysisApi`, `bindingContext`, `analyze { }`, …
    Typed,
    /// Whitespace, comment and KDoc navigation (`visitComment`, `docComment`, `nextSibling` onto
    /// leaves, `PsiComment`, `KDoc*`, `nextLeaf`, …).
    CommentNavigation,
    /// Autocorrect and PSI mutation (`KtPsiFactory`, `replace`, `modifiedText`).
    PsiMutation,
    /// A second visitor object walking a subtree (`object : KtTreeVisitorVoid() {…}`).
    NestedVisitor,
    /// Capture groups of a regex result (`groupValues`, `destructured`, `$1` replacements).
    RegexCaptures,
    /// `try` / `catch` / `finally`, `runCatching`.
    TryCatch,
    /// Files, environment, system properties, time, randomness, printing.
    IoEnv,
    /// Threads, locks, atomics, concurrent or identity maps.
    Concurrency,
    /// `suspend`, `sequence { }`, coroutine builders.
    Coroutines,
    /// `::class` beyond `simpleName` / `java`, `KClass` APIs.
    Reflection,
    /// Iterating a `HashMap` / `HashSet` whose order would show.
    HashOrder,
    /// `toString()` of a PSI element (its debug name) until an oracle row proves it.
    PsiToString,
    /// Kotlin's static choice (overload by declared type, extension vs member) could differ from
    /// dispatch on the run-time class.
    StaticDispatch,
    /// A member not in the builtin table, or a row not yet verified: `Owner.member`.
    UnknownMember(String),
    /// A visitor method or detekt hook not in the generation's delegation table.
    UnknownHook(String),
    /// A class neither in the module nor in the PSI / builtin tables.
    UnknownClass(String),
    /// Kotlin syntax the lowering does not cover: the construct's name.
    Syntax(String),
    /// Mutation of top-level or object state that two files would share.
    SharedState,
    /// The provider's rule list could not be read, or the provider is refused.
    Provider,
    /// The rule reaches a refused helper; `Refusal::via` names the path.
    Reaches,
    /// The rule set id or rule id cannot be worked out.
    Identity,
    /// The rule reaches a file of the module greenlight parses with errors.
    SyntaxError,
    /// The build does not execute source rules yet (the E0 stubs): the inventory keeps v0.2.4's
    /// wording.
    NotImplemented,
}

impl RefusalKind {
    /// The stable id.
    pub fn id(&self) -> String {
        match self {
            RefusalKind::Typed => "typed".into(),
            RefusalKind::CommentNavigation => "comment-navigation".into(),
            RefusalKind::PsiMutation => "psi-mutation".into(),
            RefusalKind::NestedVisitor => "nested-visitor".into(),
            RefusalKind::RegexCaptures => "regex-captures".into(),
            RefusalKind::TryCatch => "try-catch".into(),
            RefusalKind::IoEnv => "io-env".into(),
            RefusalKind::Concurrency => "concurrency".into(),
            RefusalKind::Coroutines => "coroutines".into(),
            RefusalKind::Reflection => "reflection".into(),
            RefusalKind::HashOrder => "hash-order".into(),
            RefusalKind::PsiToString => "psi-toString".into(),
            RefusalKind::StaticDispatch => "static-dispatch".into(),
            RefusalKind::UnknownMember(m) => format!("unknown-member:{m}"),
            RefusalKind::UnknownHook(h) => format!("unknown-hook:{h}"),
            RefusalKind::UnknownClass(c) => format!("unknown-class:{c}"),
            RefusalKind::Syntax(s) => format!("syntax:{s}"),
            RefusalKind::SharedState => "shared-state".into(),
            RefusalKind::Provider => "provider".into(),
            RefusalKind::Reaches => "reaches".into(),
            RefusalKind::Identity => "identity".into(),
            RefusalKind::SyntaxError => "syntax-error".into(),
            RefusalKind::NotImplemented => "not-implemented".into(),
        }
    }

    /// The reason as `rules --sources` words it (`Blocker::reason`).
    pub fn reason(&self) -> &'static str {
        match self {
            RefusalKind::Typed => "needs type resolution",
            RefusalKind::CommentNavigation => "comment, whitespace or KDoc navigation",
            RefusalKind::PsiMutation => "autocorrect or PSI mutation",
            RefusalKind::NestedVisitor => "a nested visitor",
            RefusalKind::RegexCaptures => "regex capture groups",
            RefusalKind::TryCatch => "try / catch",
            RefusalKind::IoEnv => "files, environment or output",
            RefusalKind::Concurrency => "concurrency",
            RefusalKind::Coroutines => "coroutines",
            RefusalKind::Reflection => "reflection",
            RefusalKind::HashOrder => "hash-ordered iteration",
            RefusalKind::PsiToString => "toString() of a PSI element",
            RefusalKind::StaticDispatch => "static dispatch could differ",
            RefusalKind::UnknownMember(_) => "not in the allow-list",
            RefusalKind::UnknownHook(_) => "visitor method not in the delegation table",
            RefusalKind::UnknownClass(_) => "unknown class",
            RefusalKind::Syntax(_) => "Kotlin syntax outside the subset",
            RefusalKind::SharedState => "state shared across files",
            RefusalKind::Provider => "provider not readable",
            RefusalKind::Reaches => "reaches a refused helper",
            RefusalKind::Identity => "id not read",
            RefusalKind::SyntaxError => "syntax error in the rule module",
            RefusalKind::NotImplemented => "source execution arrives in v0.3.0",
        }
    }
}

/// A refusal: the kind, the construct as written (shortened: `try { … }`, `.nextSibling`), its
/// place, and the call path from the rule's entry point when it is in a helper
/// (`visitCallExpression > isBanned`).
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Refusal {
    pub kind: RefusalKind,
    pub construct: String,
    pub loc: SrcLoc,
    pub via: Vec<String>,
}

impl Refusal {
    pub fn new(kind: RefusalKind, construct: impl Into<String>, loc: SrcLoc) -> Refusal {
        Refusal { kind, construct: construct.into(), loc, via: Vec::new() }
    }

    /// The stub refusal of a build that does not execute source rules (`NotImplemented`).
    pub fn not_implemented(loc: SrcLoc) -> Refusal {
        Refusal::new(RefusalKind::NotImplemented, "", loc)
    }

    /// `` `construct` (id) at file:line:col via a > b ``: what `rules --sources` prints as the
    /// reason a rule does not run.
    pub fn message(&self) -> String {
        if self.kind == RefusalKind::NotImplemented {
            return self.kind.reason().to_string();
        }
        let mut s = format!("`{}` ({}) at {}:{}:{}", self.construct, self.kind.id(), self.loc.file, self.loc.line, self.loc.col);
        if !self.via.is_empty() {
            s.push_str(" via ");
            s.push_str(&self.via.join(" > "));
        }
        s
    }

    /// The inventory's blocker for this refusal.
    pub fn blocker(&self) -> Blocker {
        Blocker { construct: self.construct.clone(), reason: self.kind.reason(), loc: self.loc.clone() }
    }
}

/// What the loader decided for one rule.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Admission {
    Admitted,
    Refused(Refusal),
}

/// Why evaluation of a rule stopped at run time (`docs/RULESRC.md`, "Runtime stops"). A stop
/// drops every finding of the rule for the whole run (every file, every `[[detekt.sets]]` run)
/// and is warned about once.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Stop {
    pub kind: StopKind,
    /// What happened, for the warning (`null receiver of .text`).
    pub detail: String,
    /// Where in the rule module, when known.
    pub at: Option<SrcLoc>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StopKind {
    /// The JVM would have thrown this (`NullPointerException`, `ClassCastException`,
    /// `IndexOutOfBoundsException`, `NoSuchElementException`, `IllegalStateException`, …): detekt
    /// would have failed the run.
    Exception(&'static str),
    Budget(Budget),
    /// A row or construct met a value it has no exact answer for.
    Unsupported,
    /// A type question (`KaType.isBooleanType`, …) greenlight cannot answer for certain (an
    /// inferred, platform or unresolved type): the rule reports nothing for the node or file it
    /// was asked on (`run.rs`, withholding), or stops where that cannot be isolated.
    TypeUnknown,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Budget {
    /// Evaluation steps per rule per file.
    Steps,
    /// Call depth (recursion).
    Depth,
    /// Size of one collection or string.
    Size,
}

/// The limits of one rule on one file.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Budgets {
    pub steps: u64,
    pub depth: u32,
    pub size: u32,
}

/// The default limits: generous for any real rule (the corpus' rules take thousands of steps per
/// file), small enough that a loop that does not end costs seconds, not hours.
pub const BUDGETS: Budgets = Budgets { steps: 50_000_000, depth: 512, size: 10_000_000 };

impl Stop {
    pub fn new(kind: StopKind, detail: impl Into<String>) -> Stop {
        Stop { kind, detail: detail.into(), at: None }
    }

    pub fn exception(name: &'static str, detail: impl Into<String>) -> Stop {
        Stop::new(StopKind::Exception(name), detail)
    }

    pub fn unsupported(detail: impl Into<String>) -> Stop {
        Stop::new(StopKind::Unsupported, detail)
    }

    pub fn type_unknown(detail: impl Into<String>) -> Stop {
        Stop::new(StopKind::TypeUnknown, detail)
    }

    /// `NullPointerException (x!! on null) at R.kt:12:9`.
    pub fn message(&self) -> String {
        let what = match self.kind {
            StopKind::Exception(e) => e.to_string(),
            StopKind::Budget(Budget::Steps) => "step budget exhausted".to_string(),
            StopKind::Budget(Budget::Depth) => "call depth exceeded".to_string(),
            StopKind::Budget(Budget::Size) => "size limit exceeded".to_string(),
            StopKind::Unsupported => "unsupported at run time".to_string(),
            StopKind::TypeUnknown => "a type greenlight cannot tell for certain".to_string(),
        };
        let mut s = if self.detail.is_empty() { what } else { format!("{what} ({})", self.detail) };
        if let Some(at) = &self.at {
            s.push_str(&format!(" at {}:{}:{}", at.file, at.line, at.col));
        }
        s
    }
}
