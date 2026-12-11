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
