//! The hand-off: a detekt configuration for exactly the source rules greenlight does not run,
//! and the `[import]` lines that bring that run's report back.
//!
//! `greenlight rules --sources --not-running --format detekt-yml` prints it. The JVM detekt run
//! then checks those rules and no others, and greenlight takes its findings into the one
//! baseline and gate (`docs/CUSTOM-RULES.md`, section 4).

use super::{Activation, RuleSources, NOT_IN_THIS_RELEASE};
use crate::config::Config;
use crate::yaml::{self, Yaml};

/// Where the snippet says the JVM run writes its report.
pub const REPORT_PATH: &str = "build/reports/detekt/rule-sources.xml";

fn set_key(map: &mut Vec<(String, Yaml)>, key: &str, value: Yaml) {
    match map.iter_mut().find(|(k, _)| k == key) {
        Some(e) => e.1 = value,
        None => map.push((key.to_string(), value)),
    }
}

/// `active: true` as the map's first key.
fn activate(map: &mut Vec<(String, Yaml)>) {
    map.retain(|(k, _)| k != "active");
    map.insert(0, ("active".to_string(), Yaml::Scalar("true".into())));
}

/// The configuration: per rule set, the set's own keys as the project's configuration has them,
/// and each not-running rule with the settings in effect for it (the module's `config.yml`
/// under the project's, when the project builds upon the default configuration) and
/// `active: true`. Rules whose id was not read cannot be written and are listed in a comment.
pub fn detekt_yml(s: &RuleSources, cfg: &Config) -> String {
    let mut sets: Vec<(String, Yaml)> = Vec::new();
    let mut unwritten: Vec<String> = Vec::new();
    let mut written = 0;
    for row in s.rows.iter().filter(|r| r.needs_jvm()) {
        let (module, set, rule) = (&s.inventory.modules[row.module], s.set_of(row), s.rule_of(row));
        let (Some(set_id), Some(rule_id)) = (&set.id, &rule.id) else {
            let what = match &row.activation {
                Activation::Unknown(w) => w.clone(),
                _ => "id not read".to_string(),
            };
            unwritten.push(format!("{} > {} ({}): {what}", set.shown_id(), rule.shown_id(), rule.loc));
            continue;
        };
        let project = cfg.detekt.get(set_id);
        let bundled = if cfg.detekt_defaults_in_effect() { module.config_yml.as_ref().and_then(|(_, y)| y.get(set_id)) } else { None };
        if !sets.iter().any(|(k, _)| k == set_id) {
            // The set's own keys (`active`, `severity`, `excludes`): everything that is not a rule.
            let mut own: Vec<(String, Yaml)> = Vec::new();
            for node in [bundled, project].into_iter().flatten() {
                if let Yaml::Map(entries) = node {
                    for (k, v) in entries.iter().filter(|(_, v)| !matches!(v, Yaml::Map(_))) {
                        set_key(&mut own, k, v.clone());
                    }
                }
            }
            activate(&mut own);
            sets.push((set_id.clone(), Yaml::Map(own)));
        }
        let node = yaml::merge(bundled.and_then(|b| b.get(rule_id)).cloned().unwrap_or(Yaml::Null), project.and_then(|p| p.get(rule_id)).cloned().unwrap_or(Yaml::Null));
        let mut entries = match node {
            Yaml::Map(m) => m,
            _ => Vec::new(),
        };
        activate(&mut entries);
        if let Some((_, Yaml::Map(set_entries))) = sets.iter_mut().find(|(k, _)| k == set_id) {
            if !set_entries.iter().any(|(k, _)| k == rule_id) {
                set_entries.push((rule_id.clone(), Yaml::Map(entries)));
                written += 1;
            }
        }
    }
    let mut out = String::new();
    out.push_str(&format!("# detekt configuration for the rules of `[detekt] rule-sources` that greenlight {} does not run.\n", env!("CARGO_PKG_VERSION")));
    if super::run::EXECUTION {
        out.push_str(&format!("# The active ones greenlight does not run (`greenlight rules --sources` says why for each): {written}.\n"));
    } else {
        out.push_str(&format!("# No source rule runs in this release ({NOT_IN_THIS_RELEASE}), so these are all the active ones: {written}.\n"));
    }
    out.push_str("#\n# Run detekt with only this configuration and the rule module, and give greenlight the report:\n#\n");
    out.push_str("#   java -jar detekt-cli-VERSION-all.jar --input . --base-path \"$PWD\" \\\n");
    out.push_str("#     --disable-default-rulesets --plugins RULE-MODULE.jar --config THIS-FILE \\\n");
    out.push_str(&format!("#     --report checkstyle:{REPORT_PATH}      (detekt 1.x: --report xml:…)\n#\n"));
    out.push_str("# and in greenlight.toml:\n#\n#   [import]\n");
    out.push_str(&format!("#   detekt = [\"{REPORT_PATH}\"]\n#\n"));
    out.push_str("# docs/CUSTOM-RULES.md (\"Rules you already have as jars\") has the Gradle form and the caveats.\n");
    for u in &unwritten {
        out.push_str(&format!("# NOT WRITTEN, add by hand: {u}\n"));
    }
    if sets.is_empty() {
        out.push_str("# (no active source rule: nothing to hand off)\n");
        return out;
    }
    write_map(&sets, 0, &mut out);
    out
}

/// YAML for detekt to read: `true`, `false` and numbers plain (detekt reads `active` and numeric
/// options by type: a quoted `'true'` is a string), plain words plain, anything else single-quoted.
/// (`yaml::to_text` quotes every scalar, which suits greenlight's own reader, not detekt's.)
fn write_map(m: &[(String, Yaml)], indent: usize, out: &mut String) {
    for (k, v) in m {
        out.push_str(&" ".repeat(indent));
        out.push_str(&scalar(k, false));
        out.push(':');
        write_value(v, indent, out);
    }
}

fn write_value(v: &Yaml, indent: usize, out: &mut String) {
    match v {
        Yaml::Map(m) if !m.is_empty() => {
            out.push('\n');
            write_map(m, indent + 2, out);
        }
        Yaml::Map(_) => out.push_str(" {}\n"),
        Yaml::List(l) if l.iter().all(|i| matches!(i, Yaml::Scalar(_))) => {
            let items: Vec<String> = l.iter().map(|i| if let Yaml::Scalar(s) = i { scalar(s, true) } else { String::new() }).collect();
            out.push_str(&format!(" [{}]\n", items.join(", ")));
        }
        Yaml::List(l) => {
            out.push('\n');
            for i in l {
                out.push_str(&" ".repeat(indent + 2));
                out.push('-');
                write_value(i, indent + 2, out);
            }
        }
        Yaml::Scalar(s) => {
            out.push(' ');
            out.push_str(&scalar(s, true));
            out.push('\n');
        }
        Yaml::Null => out.push_str(" ~\n"),
    }
}

/// A key or value: plain when YAML reads it back as the same thing, else single-quoted. `typed`:
/// `true`, `false` and numbers stay plain (values; a key is always a string).
fn scalar(s: &str, typed: bool) -> String {
    let number = !s.is_empty() && s.trim_start_matches('-').bytes().all(|b| b.is_ascii_digit() || b == b'.') && s.trim_start_matches('-').bytes().any(|b| b.is_ascii_digit()) && s.matches('.').count() <= 1;
    if typed && (s == "true" || s == "false" || number) {
        return s.to_string();
    }
    let word = s.bytes().next().is_some_and(|b| b.is_ascii_alphabetic() || b == b'_') && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.' | b'/'));
    // Words YAML 1.1 (snakeyaml, detekt's reader) takes for something else.
    let special = matches!(s.to_ascii_lowercase().as_str(), "true" | "false" | "yes" | "no" | "on" | "off" | "y" | "n" | "null");
    if word && !special {
        s.to_string()
    } else {
        format!("'{}'", s.replace('\'', "''"))
    }
}
