//! The host values of detekt's API: what `Config`, `Entity`, `Finding`, `Issue` and the rest are
//! at run time. Each is a `HostValue` of one `HostClass`; rows (`rows.rs`) construct and read
//! them. Values live on one worker thread, for one rule instance on one file.

use super::{ConfigNode, ReportAt};
use crate::rulesrc::allow::HostClass;
use crate::rulesrc::ir::ClassRef;
use crate::rulesrc::psi::PsiId;
use crate::rulesrc::value::{HostValue, KStr, StateSink, Value};
use std::any::Any;
use std::cell::RefCell;

macro_rules! host {
    ($t:ty, $class:expr) => {
        impl HostValue for $t {
            fn class(&self) -> ClassRef {
                ClassRef::Host($class)
            }

            fn as_any(&self) -> &dyn Any {
                self
            }
        }
    };
    // With the values it holds and its other state (`HostValue::shared_state`).
    ($t:ty, $class:expr, |$me:ident, $s:ident| $body:block) => {
        impl HostValue for $t {
            fn class(&self) -> ClassRef {
                ClassRef::Host($class)
            }

            fn as_any(&self) -> &dyn Any {
                self
            }

            fn shared_state(&self, $s: &mut dyn StateSink) {
                let $me = self;
                $body
            }
        }
    };
}

/// `Config`: a node of the effective detekt configuration.
pub struct ConfigVal {
    pub node: ConfigNode,
}
host!(ConfigVal, HostClass::Config);

/// `Entity`: where a finding is and what names it in a baseline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntityVal {
    pub at: ReportAt,
    /// `Entity.from(elementToReport, elementForSignature)`: the element whose signature it is.
    pub signature: Option<PsiId>,
}
host!(EntityVal, HostClass::Entity);

/// `SourceLocation(line, column)`.
pub struct SourceLocationVal {
    pub line: i32,
    pub col: i32,
}
host!(SourceLocationVal, HostClass::SourceLocation);

impl SourceLocationVal {
    fn key(&self) -> (i32, i32) {
        (self.line, self.col)
    }
}

/// `TextLocation(start, end)`.
pub struct TextLocationVal {
    pub start: i32,
    pub end: i32,
}
host!(TextLocationVal, HostClass::TextLocation);

/// `Location(source, endSource, text, path)`: only the start is read (a finding's line and
/// column).
pub struct LocationVal {
    pub line: i32,
    pub col: i32,
}
host!(LocationVal, HostClass::Location);

/// 2.x `Finding(entity, message, references, suppressReasons)` and 1.x `CodeSmell(issue, entity,
/// message, ...)`.
pub struct FindingVal {
    pub class: HostClass,
    /// 1.x: the issue's id and description (an empty message is reported as the description).
    pub issue: Option<(KStr, KStr)>,
    pub entity: EntityVal,
    pub message: KStr,
}

impl HostValue for FindingVal {
    fn class(&self) -> ClassRef {
        ClassRef::Host(self.class)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

/// 1.x `Issue(id, severity, description, debt)`.
pub struct IssueVal {
    pub id: KStr,
    pub severity: Value,
    pub description: KStr,
    pub debt: Value,
}
host!(IssueVal, HostClass::Issue, |me, s| {
    s.value(&me.severity);
    s.value(&me.debt);
});

/// 1.x `Severity.X`.
pub struct SeverityVal(pub &'static str);
host!(SeverityVal, HostClass::Severity);

/// 1.x `Debt(days, hours, mins)`.
pub struct DebtVal {
    pub days: i32,
    pub hours: i32,
    pub mins: i32,
}
host!(DebtVal, HostClass::Debt);

/// 2.x `RuleSetId(value)`.
pub struct RuleSetIdVal(pub KStr);

impl HostValue for RuleSetIdVal {
    fn class(&self) -> ClassRef {
        ClassRef::Host(HostClass::RuleSetId)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn host_eq(&self, other: &dyn HostValue) -> Option<bool> {
        Some(other.as_any().downcast_ref::<RuleSetIdVal>().is_some_and(|o| o.0 == self.0))
    }

    fn host_hash(&self) -> Option<u64> {
        Some(crate::rulesrc::value::java_string_hash(&self.0) as u32 as u64)
    }
}

/// 2.x `RuleName(value)`.
pub struct RuleNameVal(pub KStr);

impl HostValue for RuleNameVal {
    fn class(&self) -> ClassRef {
        ClassRef::Host(HostClass::RuleName)
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn host_eq(&self, other: &dyn HostValue) -> Option<bool> {
        Some(other.as_any().downcast_ref::<RuleNameVal>().is_some_and(|o| o.0 == self.0))
    }

    fn host_hash(&self) -> Option<u64> {
        Some(crate::rulesrc::value::java_string_hash(&self.0) as u32 as u64)
    }
}

/// `RuleSet(id, rules)`.
pub struct RuleSetVal {
    pub id: Value,
    pub rules: Value,
}
host!(RuleSetVal, HostClass::RuleSet, |me, s| {
    s.value(&me.id);
    s.value(&me.rules);
});

/// What `config(default)` returns: the `ReadOnlyProperty` of an option, read once per instance.
pub struct ConfigPropertyVal {
    pub default: Value,
    pub transform: Option<Value>,
    pub cache: RefCell<Option<Value>>,
}
host!(ConfigPropertyVal, HostClass::ConfigProperty, |me, s| {
    // The cache, filled on the first read with what every read gives (the default and the
    // transform are walked: a transform that holds state says so itself).
    s.mutable_unread();
    s.value(&me.default);
    if let Some(t) = &me.transform {
        s.value(t);
    }
    match &*me.cache.borrow() {
        Some(v) => {
            s.data(1);
            s.value(v);
        }
        None => s.data(0),
    }
});

impl SourceLocationVal {
    /// `SourceLocation` is `Comparable`: line, then column.
    pub fn compare(&self, other: &SourceLocationVal) -> std::cmp::Ordering {
        self.key().cmp(&other.key())
    }
}
