//! Engine integration. **Frozen interface (E0); owner: P-detekt.** Frozen: `EXECUTION`,
//! `Session`, `register`, `drop_stopped`, `SourceRule`, `to_raw`, `is_source_meta`.
//!
//! Admitted source rules join every detekt run (the main run and each `[[detekt.sets]]` run) as
//! `KtRule`s, one per rule, each with a leaked `RuleMeta` of `Origin::Custom` whose state the
//! Custom branch of `config::rule_state` decides (active, excludes, includes, aliases,
//! ignoreAnnotated, severity). Per file, per active source rule, on the worker thread
//! (`KtRule::file`, which the engine calls for `.kt` and `.kts` files alike):
//!
//! 1. the file's view (`psi::view_for`, shared by the source rules of the file); a file with
//!    syntax errors is skipped (`PsiView::has_errors`);
//! 2. a fresh `eval::Interp` and a fresh rule instance (`Interp::instantiate` with the rule's
//!    `detekt::ConfigNode`): one instance per file, as detekt;
//! 3. `detekt::run_rule`; on `Ok`, each `Reported` -> `to_raw` -> the sink; on a stop, nothing is
//!    reported and the stop is recorded in the run's `Session`;
//! 4. after the run, `drop_stopped` removes every finding of every stopped rule (all files, all
//!    runs: the session is shared by the main run and its `[[detekt.sets]]` runs), and the CLI
//!    prints `Session::warnings` (one per stopped rule).

#![allow(dead_code)]

use super::detekt::Reported;
use super::load::Loaded;
use super::psi::FileCx;
use super::spec::Stop;
use super::RuleSources;
use crate::config::Config;
use crate::engine::Finding;
use crate::kotlin::KtFile;
use crate::rules::{KtRule, Raw, Registry, RuleMeta, Sink};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// Whether admission decides statuses and admitted rules run. `false` in E0: every rule is
/// reported `NotRun("source execution arrives in v0.3.0")` as in v0.2.4, so the inventory,
/// warnings and `require-rule-sources` behave exactly as before. P-detekt sets it to `true` when
/// the first rule runs end to end (and updates `tests.rs` / `tests/rule_sources.rs`).
pub const EXECUTION: bool = false;

/// What one check run learns about its source rules while it runs: the modules read once, which
/// rules stopped, and the warnings to print. Shared (cloned handle) by the main run's `Config` and
/// its `[[detekt.sets]]` runs' (`Config::detekt_set_config`).
#[derive(Clone, Default)]
pub struct Session(Arc<Mutex<Log>>);

#[derive(Default)]
struct Log {
    /// The modules, read for (root, dirs).
    loaded: Option<((PathBuf, Vec<String>), Arc<Loaded>)>,
    /// (rule set, rule id) -> the first stop and the file it happened in.
    stopped: BTreeMap<(String, String), (Stop, String)>,
    warnings: Vec<String>,
}

impl Session {
    fn log(&self) -> std::sync::MutexGuard<'_, Log> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// The modules of `cfg.rule_sources`, read, lowered and admitted the first time a run of this
    /// session asks.
    pub fn loaded(&self, cfg: &Config) -> Arc<Loaded> {
        let key = (cfg.root.clone(), cfg.rule_sources.clone());
        let mut log = self.log();
        if let Some((k, l)) = &log.loaded {
            if *k == key {
                return l.clone();
            }
        }
        let l = Arc::new(super::load::load(&cfg.root, &cfg.rule_sources));
        log.loaded = Some((key, l.clone()));
        l
    }

    /// Forget the stops and warnings of an earlier run of the same engine (`Engine::run`); the
    /// modules read stay.
    pub fn begin_run(&self) {
        let mut log = self.log();
        log.stopped.clear();
        log.warnings.clear();
    }

    /// Record that a rule stopped on a file. The kept stop is the one of the smallest file path
    /// (files are checked in parallel; this makes the warning deterministic).
    pub fn record_stop(&self, set: &str, rule: &str, file: &str, stop: Stop) {
        let mut log = self.log();
        let key = (set.to_string(), rule.to_string());
        match log.stopped.get(&key) {
            Some((_, f)) if f.as_str() <= file => {}
            _ => {
                log.stopped.insert(key, (stop, file.to_string()));
            }
        }
    }

    pub fn is_stopped(&self, set: &str, rule: &str) -> bool {
        self.log().stopped.contains_key(&(set.to_string(), rule.to_string()))
    }

    pub fn any_stopped(&self) -> bool {
        !self.log().stopped.is_empty()
    }

    pub fn warn(&self, w: String) {
        let mut log = self.log();
        if !log.warnings.contains(&w) {
            log.warnings.push(w);
        }
    }

    /// The warnings to print after the run: one per stopped rule, then the others.
    pub fn warnings(&self) -> Vec<String> {
        let log = self.log();
        let mut out: Vec<String> = log.stopped.iter().map(|((set, id), (stop, file))| format!("rule sources: {set} > {id} stopped on {file}: {}; none of its findings are reported", stop.message())).collect();
        out.extend(log.warnings.iter().cloned());
        out
    }
}

/// The metas of the source rules registered in this process, by address (a meta is leaked once
/// per rule per run; `drop_stopped` and baseline import tell them from packs' by this).
static SOURCE_METAS: Mutex<Vec<usize>> = Mutex::new(Vec::new());

/// Leak a meta for a source rule and remember it as one.
pub fn leak_meta(meta: RuleMeta) -> &'static RuleMeta {
    let m: &'static RuleMeta = Box::leak(Box::new(meta));
    SOURCE_METAS.lock().unwrap_or_else(|e| e.into_inner()).push(m as *const RuleMeta as usize);
    m
}

/// Whether a meta is a source rule's.
pub fn is_source_meta(m: &RuleMeta) -> bool {
    SOURCE_METAS.lock().unwrap_or_else(|e| e.into_inner()).contains(&(m as *const RuleMeta as usize))
}

/// Add the admitted rules of `sources` to a run's registry (main run and `[[detekt.sets]]` runs
/// alike). E0: nothing (`EXECUTION` is false and nothing is admitted).
pub fn register(_cfg: &Config, _registry: &mut Registry, _sources: &RuleSources, _loaded: &Arc<Loaded>) {}

/// Remove the findings of every source rule that stopped in this run (`Engine::run`, after the
/// `[[detekt.sets]]` runs are merged: `merge_run` maps a set's metas to the main run's by origin
/// and id, so `register` gives every source rule a meta in every run, active or not).
pub fn drop_stopped(cfg: &Config, metas: &[&'static RuleMeta], findings: &mut Vec<Finding>) {
    let session = &cfg.rulesrc_session;
    if !session.any_stopped() {
        return;
    }
    let stopped: Vec<bool> = metas.iter().map(|m| is_source_meta(m) && session.is_stopped(m.set, m.id)).collect();
    findings.retain(|f| !stopped.get(f.rule as usize).copied().unwrap_or(false));
}

/// A source rule as the engine runs it.
pub struct SourceRule {
    pub meta: &'static RuleMeta,
    pub loaded: Arc<Loaded>,
    /// Its place: `loaded.rule(module, set, rule)`.
    pub module: usize,
    pub set: usize,
    pub rule: usize,
    pub session: Session,
}

impl KtRule for SourceRule {
    fn meta(&self) -> &'static RuleMeta {
        self.meta
    }

    /// E0: reports nothing.
    fn file(&self, _f: &KtFile, _out: &mut Sink) {}
}

/// A reported finding as the engine's `Raw`: `node` the nearest node of greenlight's tree at or
/// above the entity's element (`PsiView::k_anchor`: suppression and signature), `off` the byte
/// offset of its location (`Utf16Map::to_byte`), `sig` the element's bytes when it is not that
/// node itself (a leaf or a synthetic element) or `(SIG_NODE, n)` for a separate signature
/// element. E0: none.
pub fn to_raw(_cx: &FileCx<'_>, _rule: u16, _r: &Reported) -> Option<Raw> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::{Origin, Severity};

    fn meta(id: &'static str) -> RuleMeta {
        RuleMeta { id, origin: Origin::Custom, set: "team", default_active: false, severity: Severity::Error, default_excludes: &[], aliases: &[] }
    }

    #[test]
    fn a_stop_drops_every_finding_of_its_rule_and_warns_once() {
        let cfg = Config::new(std::env::temp_dir());
        let stopping = leak_meta(meta("NoFoo"));
        let other = leak_meta(meta("NoBar"));
        // A pack's rule of the same set and id is not a source rule.
        let pack: &'static RuleMeta = Box::leak(Box::new(meta("NoFoo")));
        let metas = vec![stopping, other, pack];
        let finding = |rule: u16| Finding { rule, file: 0, line: 1, col: 1, msg: String::new(), anchor: 0, severity: None, node: u32::MAX, sig: crate::rules::NO_SIG, alt: crate::rules::NO_SIG };
        let mut findings: Vec<Finding> = (0..3).map(finding).collect();
        drop_stopped(&cfg, &metas, &mut findings);
        assert_eq!(findings.len(), 3);
        let s = cfg.rulesrc_session.clone();
        s.record_stop("team", "NoFoo", "b/B.kt", Stop::unsupported("x"));
        s.record_stop("team", "NoFoo", "a/A.kt", Stop::unsupported("y"));
        s.record_stop("team", "NoFoo", "c/C.kt", Stop::unsupported("z"));
        drop_stopped(&cfg, &metas, &mut findings);
        assert_eq!(findings.iter().map(|f| f.rule).collect::<Vec<_>>(), vec![1, 2]);
        let w = cfg.rulesrc_session.warnings();
        assert_eq!(w.len(), 1);
        assert!(w[0].starts_with("rule sources: team > NoFoo stopped on a/A.kt: "), "{}", w[0]);
        assert!(w[0].contains('y'), "{}", w[0]);
    }

    #[test]
    fn a_session_reads_the_modules_once() {
        let mut cfg = Config::new(std::env::temp_dir().join("gl-rulesrc-no-such-root"));
        cfg.rule_sources = vec!["rules".into()];
        let a = cfg.rulesrc_session.loaded(&cfg);
        let b = cfg.rulesrc_session.clone().loaded(&cfg);
        assert!(Arc::ptr_eq(&a, &b));
        assert_eq!(a.inventory.modules.len(), 1);
    }
}
