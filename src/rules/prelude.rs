//! What a rule file needs, in one import.

pub use crate::config::RuleConfig;
pub use crate::kotlin::{CommentKind, KtFile, Soft, Tok, K, T};
pub use crate::java;
pub use crate::regex::Regex;
pub use crate::project::{class_flags, core, res_flags, Project, ProjectSink};
pub use crate::rules::android::*;
pub use crate::rules::psi::*;
pub use crate::rules::{Fact, KtRule, LintCheck, Origin, RuleMeta, Severity, Sink, Str, XmlKind, ALL, ALL_RESOURCES, ALL_XML};
pub use crate::xml::{Attr, XmlFile};
