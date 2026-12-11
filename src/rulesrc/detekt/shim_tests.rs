//! The detekt API shim against a mock host: the rows called as the evaluator calls them, with no
//! evaluator, PSI view or rule module. What each row does is what the committed real-detekt
//! outputs (`tests/fixtures/rulesrc`) measured; these tests keep the rows to it.

use super::*;
use crate::rulesrc::allow::{Args, Host, HostClass, MemberKind, Owner, Row, RowStatus, Source, Table};
use crate::rulesrc::eval::Interp;
use crate::rulesrc::ir::{ClassRef, Pos, Ty};
use crate::rulesrc::psi::{FileCx, PsiId, VisitMethod};
use crate::rulesrc::spec::{Budgets, Stop, BUDGETS};
use crate::rulesrc::value::{KStr, Obj, Res, Unwind, Value};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// A host that records the member calls it is asked for and answers the few the shim makes.
struct Mock {
    gen: ApiGen,
    /// `visitCondition`'s answer.
    condition: Value,
    /// `get_member(_, "issue")`'s answer (1.x rules).
    issue: Value,
    calls: Vec<String>,
    invoked: Cell<u32>,
}

impl Mock {
    fn new(gen: ApiGen) -> Mock {
        Mock { gen, condition: Value::Bool(true), issue: Value::Null, calls: Vec::new(), invoked: Cell::new(0) }
    }
}

impl Host for Mock {
    fn gen(&self) -> ApiGen {
        self.gen
    }

    fn file(&self) -> Option<FileCx<'_>> {
        None
    }

    fn budgets(&self) -> Budgets {
        BUDGETS
    }

    /// A transform: adds one to an Int.
    fn invoke(&mut self, _f: &Value, args: &[Value]) -> Res<Value> {
        self.invoked.set(self.invoked.get() + 1);
        match args.first() {
            Some(Value::Int(i)) => Ok(Value::Int(i + 1)),
            Some(v) => Ok(v.clone()),
            None => Ok(Value::Unit),
        }
    }

    fn invoke_with_receiver(&mut self, _f: &Value, _recv: Value, _args: &[Value]) -> Res<Value> {
        Err(self.stop(Stop::unsupported("invoke_with_receiver")))
    }

    fn call_member(&mut self, _recv: &Value, name: &str, _args: &[Value]) -> Res<Value> {
        self.calls.push(name.to_string());
        Ok(if name == "visitCondition" { self.condition.clone() } else { Value::Unit })
    }

    fn get_member(&mut self, _recv: &Value, name: &str) -> Res<Value> {
        match name {
            "issue" => Ok(self.issue.clone()),
            _ => Err(self.stop(Stop::unsupported(format!("get_member {name}")))),
        }
    }

    fn equals(&mut self, a: &Value, b: &Value) -> Res<bool> {
        Ok(a.same(b))
    }

    fn hash(&mut self, _v: &Value) -> Res<u64> {
        Ok(0)
    }

    fn to_kstring(&mut self, _v: &Value) -> Res<KStr> {
        Ok(KStr::new(""))
    }

    fn compare(&mut self, _a: &Value, _b: &Value) -> Res<std::cmp::Ordering> {
        Ok(std::cmp::Ordering::Equal)
    }

    fn class_of(&self, _v: &Value) -> ClassRef {
        ClassRef::Host(HostClass::Rule)
    }

    fn is_instance(&self, _v: &Value, _ty: &Ty) -> bool {
        false
    }

    fn is_subclass(&self, a: ClassRef, b: ClassRef) -> bool {
        a == b
    }

    fn class_name(&self, _c: ClassRef) -> String {
        "MyRule".to_string()
    }

    fn tick(&mut self, _n: u64) -> Res<()> {
        Ok(())
    }

    fn stop(&self, s: Stop) -> Unwind {
        Unwind::Stop(Box::new(s))
    }

    fn accept(&mut self, _node: PsiId, _visitor: &Value) -> Res<()> {
        self.calls.push("accept".to_string());
        Ok(())
    }

    fn default_visit(&mut self, _method: VisitMethod, _node: PsiId, _visitor: &Value) -> Res<()> {
        Ok(())
    }
}

fn ok<T>(r: Res<T>) -> T {
    match r {
        Ok(v) => v,
        Err(Unwind::Stop(s)) => panic!("stopped: {}", s.message()),
        Err(_) => panic!("control flow escaped"),
    }
}

/// What the stop of a failing call says.
fn stopped(r: Res<Value>) -> String {
    match r {
        Err(Unwind::Stop(s)) => s.message(),
        Ok(v) => panic!("expected a stop, got {v:?}"),
        Err(_) => panic!("control flow escaped"),
    }
}

fn member(owner: HostClass, name: &str, gen: ApiGen, n: usize) -> &'static Row {
    Table::global()
        .rows()
        .iter()
        .find(|r| r.source == Source::Detekt && matches!(r.owner, Owner::Class(ClassRef::Host(o)) if o == owner) && r.name == name && r.gens.has(gen) && r.arity.takes(n))
        .unwrap_or_else(|| panic!("no detekt row {owner:?}.{name}/{n} for {gen:?}"))
}

fn top(name: &str, gen: ApiGen, n: usize) -> &'static Row {
    Table::global().rows().iter().find(|r| r.source == Source::Detekt && matches!(r.owner, Owner::TopLevel(_)) && r.name == name && r.gens.has(gen) && r.arity.takes(n)).unwrap_or_else(|| panic!("no detekt top-level row {name}/{n} for {gen:?}"))
}

fn call(h: &mut dyn Host, row: &Row, recv: Option<Value>, args: &[Value]) -> Res<Value> {
    let args: Vec<Option<Value>> = args.iter().cloned().map(Some).collect();
    (row.f)(h, Args { recv, args: &args, type_args: &[], at: Pos::default(), data: row.data })
}

fn s(v: &str) -> Value {
    Value::str(v)
}

fn strs(v: &Value) -> Vec<String> {
    match v {
        Value::List(l) => l.borrow().items.iter().map(|i| if let Value::Str(k) = i { k.to_string_lossy() } else { format!("{i:?}") }).collect(),
        other => panic!("not a list: {other:?}"),
    }
}

/// A rule instance as the evaluator builds it: an `Obj` whose host part the constructor row set.
fn rule(h: &mut Mock, node: ConfigNode, description: Option<&str>) -> Value {
    let obj = Value::Obj(Rc::new(Obj { class: 0, fields: RefCell::new(Vec::new()), base: RefCell::new(None), ordinal: None }));
    let cfg = config_value(node);
    let ctor = member(HostClass::Rule, "Rule", h.gen, if description.is_some() { 2 } else { 1 });
    let mut args = vec![cfg];
    if let Some(d) = description {
        args.push(s(d));
    }
    let made = ok(call(h, ctor, Some(obj.clone()), &args));
    // Both evaluator conventions work: the object's base, and the returned host value.
    assert!(matches!(made, Value::Host(_)));
    assert!(rows::base_of(&obj).is_some());
    obj
}

fn node(yaml: &str, path: &[&str]) -> ConfigNode {
    ConfigNode { root: Arc::new(crate::yaml::parse(yaml)), path: path.iter().map(|p| p.to_string()).collect() }
}

const CFG: &str = "Set:\n  MyRule:\n    active: true\n    name: 'abc'\n    count: 3\n    flag: false\n    names: ['a', 'b']\n    csv: 'x, y ,z'\n    nested:\n      k: v\n    nums: [1, 2]\n    nothing:\n";

/// What `by config(default)` reads for the property `key` of a rule with `CFG`.
fn option(gen: ApiGen, key: &str, default: Value) -> Result<Value, String> {
    let mut h = Mock::new(gen);
    let (path, issue) = match gen {
        ApiGen::V2 => (vec!["Set", "MyRule"], Value::Null),
        ApiGen::V1 => (vec!["Set"], v1_issue(&mut h)),
    };
    h.issue = issue;
    let this = rule(&mut h, node(CFG, &path), (gen == ApiGen::V2).then_some("desc"));
    let delegate = ok(call(&mut h, top("config", gen, 1), None, &[default]));
    match call(&mut h, member(HostClass::ConfigProperty, "getValue", gen, 2), Some(delegate), &[this, s(key)]) {
        Ok(v) => Ok(v),
        Err(Unwind::Stop(st)) => Err(st.message()),
        Err(_) => panic!("control flow escaped"),
    }
}

fn v1_issue(h: &mut Mock) -> Value {
    let sev = ok(call(h, member(HostClass::Severity, "Style", ApiGen::V1, 0), None, &[]));
    let debt = ok(call(h, member(HostClass::Debt, "FIVE_MINS", ApiGen::V1, 0), None, &[]));
    ok(call(h, member(HostClass::Issue, "Issue", ApiGen::V1, 4), None, &[s("MyRule"), sev, s("The description."), debt]))
}

#[test]
fn an_option_is_read_as_its_default_is_typed() {
    for gen in [ApiGen::V2, ApiGen::V1] {
        assert!(matches!(option(gen, "name", s("zzz")), Ok(Value::Str(k)) if k.to_string_lossy() == "abc"), "{gen:?}");
        assert!(matches!(option(gen, "count", Value::Int(0)), Ok(Value::Int(3))), "{gen:?}");
        assert!(matches!(option(gen, "flag", Value::Bool(true)), Ok(Value::Bool(false))), "{gen:?}");
        assert_eq!(strs(&option(gen, "names", Value::list(vec![])).unwrap()), ["a", "b"], "{gen:?}");
        // Not configured, or configured empty: the default.
        assert!(matches!(option(gen, "missing", Value::Int(7)), Ok(Value::Int(7))), "{gen:?}");
        assert!(matches!(option(gen, "nothing", Value::Int(8)), Ok(Value::Int(8))), "{gen:?}");
    }
}

#[test]
fn an_int_list_reads_its_elements_as_ints() {
    let v = option(ApiGen::V2, "nums", Value::list(vec![Value::Int(0)])).unwrap();
    let Value::List(l) = v else { panic!("not a list") };
    assert!(matches!(l.borrow().items.as_slice(), [Value::Int(1), Value::Int(2)]));
}

#[test]
fn a_comma_separated_scalar_is_a_list_in_1x_only() {
    assert_eq!(strs(&option(ApiGen::V1, "csv", Value::list(vec![])).unwrap()), ["x", "y", "z"]);
    let e = option(ApiGen::V2, "csv", Value::list(vec![])).unwrap_err();
    assert!(e.contains("`csv`"), "{e}");
}

#[test]
fn a_value_of_the_wrong_type_is_a_stop_not_a_default() {
    for (key, default) in [("name", Value::Int(0)), ("count", Value::Bool(true)), ("flag", Value::Int(1)), ("nested", s("x")), ("nested", Value::list(vec![]))] {
        let e = option(ApiGen::V2, key, default).unwrap_err();
        assert!(e.contains(&format!("`{key}`")), "{e}");
    }
}

#[test]
fn a_config_delegate_reads_once_and_applies_its_transform_once() {
    let mut h = Mock::new(ApiGen::V2);
    let this = rule(&mut h, node(CFG, &["Set", "MyRule"]), Some("desc"));
    let delegate = ok(call(&mut h, top("config", ApiGen::V2, 2), None, &[Value::Int(0), Value::Unit]));
    let get = member(HostClass::ConfigProperty, "getValue", ApiGen::V2, 2);
    for _ in 0..3 {
        let v = ok(call(&mut h, get, Some(delegate.clone()), &[this.clone(), s("count")]));
        assert!(matches!(v, Value::Int(4)), "3 through the transform");
    }
    assert_eq!(h.invoked.get(), 1);
}

#[test]
fn a_v1_rule_reads_its_options_under_its_issue_id() {
    let mut h = Mock::new(ApiGen::V1);
    h.issue = v1_issue(&mut h);
    let y = "Set:\n  MyRule:\n    max: 5\n  Other:\n    max: 9\n";
    let this = rule(&mut h, node(y, &["Set"]), None);
    let vod = member(HostClass::Rule, "valueOrDefault", ApiGen::V1, 2);
    assert!(matches!(ok(call(&mut h, vod, Some(this.clone()), &[s("max"), Value::Int(1)])), Value::Int(5)));
    assert!(matches!(ok(call(&mut h, vod, Some(this), &[s("none"), Value::Int(1)])), Value::Int(1)));
}

#[test]
fn config_value_or_default_and_sub_config_read_the_node() {
    let mut h = Mock::new(ApiGen::V2);
    let cfg = config_value(node(CFG, &["Set"]));
    let sub = ok(call(&mut h, member(HostClass::Config, "subConfig", ApiGen::V2, 1), Some(cfg.clone()), &[s("MyRule")]));
    let vod = member(HostClass::Config, "valueOrDefault", ApiGen::V2, 2);
    assert!(matches!(ok(call(&mut h, vod, Some(sub), &[s("count"), Value::Int(0)])), Value::Int(3)));
    assert!(matches!(ok(call(&mut h, vod, Some(cfg), &[s("count"), Value::Int(0)])), Value::Int(0)), "not at the rule set's level");
    let empty = ok(call(&mut h, member(HostClass::Config, "empty", ApiGen::V2, 0), None, &[]));
    assert!(matches!(ok(call(&mut h, vod, Some(empty), &[s("count"), Value::Int(6)])), Value::Int(6)));
}

fn entity(h: &mut Mock, name: &str, args: &[Value]) -> Value {
    let gen = h.gen;
    ok(call(h, member(HostClass::Entity, name, gen, args.len()), None, args))
}

fn finding(h: &mut Mock, e: Value, message: &str) -> Value {
    ok(call(h, member(HostClass::Finding, "Finding", ApiGen::V2, 2), None, &[e, s(message)]))
}

fn reported(rule: &Value) -> Vec<Reported> {
    let b = rows::base_of(rule).unwrap();
    let rb = b.as_any().downcast_ref::<RuleBase>().unwrap();
    let v = rb.findings.borrow().clone();
    v
}

#[test]
fn a_2x_finding_is_reported_where_its_entity_is() {
    let mut h = Mock::new(ApiGen::V2);
    let this = rule(&mut h, ConfigNode::empty(), Some("desc"));
    let report = member(HostClass::Rule, "report", ApiGen::V2, 1);
    for (e, message) in [
        (entity(&mut h, "from", &[Value::Psi(5)]), "plain"),
        (entity(&mut h, "from", &[Value::Psi(5), Value::Int(3)]), "offset"),
        (entity(&mut h, "from", &[Value::Psi(5), Value::Psi(9)]), "signature"),
        (entity(&mut h, "atName", &[Value::Psi(7)]), "name"),
        (entity(&mut h, "atPackageOrFirstDecl", &[Value::Psi(0)]), "package"),
    ] {
        let f = finding(&mut h, e, message);
        ok(call(&mut h, report, Some(this.clone()), &[f]));
    }
    let got = reported(&this);
    let at = |i: usize| (got[i].at.clone(), got[i].signature, got[i].id.clone(), got[i].message.clone());
    assert_eq!(at(0), (ReportAt::Element { element: 5, offset: 0 }, None, None, "plain".into()));
    assert_eq!(at(1), (ReportAt::Element { element: 5, offset: 3 }, None, None, "offset".into()));
    assert_eq!(at(2), (ReportAt::Element { element: 5, offset: 0 }, Some(9), None, "signature".into()));
    assert_eq!(at(3), (ReportAt::Name { decl: 7 }, None, None, "name".into()));
    assert_eq!(at(4), (ReportAt::PackageOrFirstDecl, None, None, "package".into()));
}

#[test]
fn an_entity_at_a_location_is_a_line_and_column() {
    let mut h = Mock::new(ApiGen::V2);
    let start = ok(call(&mut h, member(HostClass::SourceLocation, "SourceLocation", ApiGen::V2, 2), None, &[Value::Int(3), Value::Int(5)]));
    let text = ok(call(&mut h, member(HostClass::TextLocation, "TextLocation", ApiGen::V2, 2), None, &[Value::Int(0), Value::Int(4)]));
    let loc = ok(call(&mut h, member(HostClass::Location, "Location", ApiGen::V2, 4), None, &[start.clone(), start, text, s("A.kt")]));
    let e = entity(&mut h, "from", &[Value::Psi(2), loc]);
    let Value::Host(e) = e else { panic!("not an Entity") };
    assert_eq!(e.as_any().downcast_ref::<EntityVal>().unwrap().at, ReportAt::LineCol { element: 2, line: 3, col: 5 });
}

#[test]
fn a_negative_offset_and_a_non_element_are_stops() {
    let mut h = Mock::new(ApiGen::V2);
    let from = member(HostClass::Entity, "from", ApiGen::V2, 2);
    assert!(stopped(call(&mut h, from, None, &[Value::Psi(1), Value::Int(-1)])).contains("negative"));
    assert!(stopped(call(&mut h, from, None, &[s("not an element")])).contains("element"));
    assert!(stopped(call(&mut h, from, None, &[Value::Psi(1), s("x")])).contains("second argument"));
}

#[test]
fn a_1x_code_smell_carries_its_issue_and_an_empty_message_is_the_description() {
    let mut h = Mock::new(ApiGen::V1);
    h.issue = v1_issue(&mut h);
    let this = rule(&mut h, ConfigNode::empty(), None);
    let smell = member(HostClass::CodeSmell, "CodeSmell", ApiGen::V1, 3);
    let report = member(HostClass::Rule, "report", ApiGen::V1, 1);
    for message in ["said", ""] {
        let e = entity(&mut h, "from", &[Value::Psi(4)]);
        let issue = h.issue.clone();
        let f = ok(call(&mut h, smell, None, &[issue, e, s(message)]));
        ok(call(&mut h, report, Some(this.clone()), &[f]));
    }
    let got = reported(&this);
    assert_eq!(got.iter().map(|r| (r.id.as_deref(), r.message.as_str())).collect::<Vec<_>>(), [(Some("MyRule"), "said"), (Some("MyRule"), "The description.")]);
}

#[test]
fn report_with_aliases_or_a_rule_set_id_is_a_stop_in_1x() {
    let mut h = Mock::new(ApiGen::V1);
    h.issue = v1_issue(&mut h);
    let this = rule(&mut h, ConfigNode::empty(), None);
    let e = entity(&mut h, "from", &[Value::Psi(4)]);
    let issue = h.issue.clone();
    let f = ok(call(&mut h, member(HostClass::CodeSmell, "CodeSmell", ApiGen::V1, 3), None, &[issue, e, s("m")]));
    let report = member(HostClass::Rule, "report", ApiGen::V1, 3);
    let aliases = Value::Set(Rc::new(RefCell::new(Default::default())));
    assert!(stopped(call(&mut h, report, Some(this), &[f, aliases, s("Set")])).contains("aliases"));
}

#[test]
fn a_correctable_code_smell_is_refused_and_auto_correct_is_false() {
    let t = Table::global();
    let find = |owner: HostClass, name: &str| t.rows().iter().find(|r| r.source == Source::Detekt && matches!(r.owner, Owner::Class(ClassRef::Host(o)) if o == owner) && r.name == name).expect("row");
    assert!(matches!(find(HostClass::CorrectableCodeSmell, "CorrectableCodeSmell").status, RowStatus::Refused(_)));
    let auto = find(HostClass::Rule, "autoCorrect");
    assert_eq!(auto.status, RowStatus::Verified);
    for gen in [ApiGen::V1, ApiGen::V2] {
        let mut h = Mock::new(gen);
        assert!(matches!(ok(call(&mut h, auto, None, &[])), Value::Bool(false)));
    }
}

#[test]
fn a_rule_without_a_description_is_a_stop_in_2x_and_a_rule_in_1x() {
    let mut h = Mock::new(ApiGen::V2);
    let obj = Value::Obj(Rc::new(Obj { class: 0, fields: RefCell::new(Vec::new()), base: RefCell::new(None), ordinal: None }));
    let ctor = member(HostClass::Rule, "Rule", ApiGen::V2, 2);
    assert!(stopped(call(&mut h, ctor, Some(obj), &[config_value(ConfigNode::empty())])).contains("description"));
    assert!(ctor.arity.takes(3) && !ctor.arity.takes(4));
    let one = member(HostClass::Rule, "Rule", ApiGen::V1, 0);
    assert!(one.arity.takes(0) && one.arity.takes(1));
}

#[test]
fn the_rule_name_is_the_class_name_and_the_description_is_the_constructors() {
    let mut h = Mock::new(ApiGen::V2);
    let this = rule(&mut h, ConfigNode::empty(), Some("Use X."));
    let name = ok(call(&mut h, member(HostClass::Rule, "ruleName", ApiGen::V2, 0), Some(this.clone()), &[]));
    let Value::Host(n) = name else { panic!("not a RuleName") };
    assert_eq!(n.as_any().downcast_ref::<RuleNameVal>().unwrap().0.to_string_lossy(), "MyRule");
    let d = ok(call(&mut h, member(HostClass::Rule, "description", ApiGen::V2, 0), Some(this), &[]));
    assert!(matches!(d, Value::Str(k) if k.to_string_lossy() == "Use X."));
}

#[test]
fn a_run_calls_pre_visit_visit_post_visit_in_order_and_returns_the_findings() {
    let mut h = Mock::new(ApiGen::V2);
    let this = rule(&mut h, ConfigNode::empty(), Some("desc"));
    let e = entity(&mut h, "from", &[Value::Psi(2)]);
    let f = finding(&mut h, e, "found");
    ok(call(&mut h, member(HostClass::Rule, "report", ApiGen::V2, 1), Some(this.clone()), &[f]));
    let out = ok(run_rule_on(&mut h, &this));
    assert_eq!(h.calls, ["preVisit", "visit", "postVisit"]);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].message, "found");
}

#[test]
fn a_1x_run_asks_visit_condition_first_and_a_false_answer_runs_nothing() {
    let mut h = Mock::new(ApiGen::V1);
    h.issue = v1_issue(&mut h);
    let this = rule(&mut h, ConfigNode::empty(), None);
    ok(run_rule_on(&mut h, &this));
    assert_eq!(h.calls, ["visitCondition", "preVisit", "visit", "postVisit"]);
    let mut h = Mock::new(ApiGen::V1);
    h.condition = Value::Bool(false);
    let out = ok(run_rule_on(&mut h, &this));
    assert!(out.is_empty());
    assert_eq!(h.calls, ["visitCondition"]);
    let mut h = Mock::new(ApiGen::V1);
    h.condition = Value::Int(1);
    assert!(stopped(run_rule_on(&mut h, &this).map(|_| Value::Unit)).contains("Boolean"));
}

#[test]
fn the_default_visit_hooks_are_rows_of_the_rule_in_both_generations() {
    for gen in [ApiGen::V2, ApiGen::V1] {
        for name in ["preVisit", "visit", "postVisit"] {
            let r = member(HostClass::Rule, name, gen, 1);
            assert_eq!(r.status, RowStatus::Verified, "{name}");
        }
    }
    assert!(Table::global().rows().iter().all(|r| !(r.source == Source::Detekt && r.name == "visitCondition" && r.gens.has(ApiGen::V2))));
}

#[test]
fn every_verified_row_names_its_evidence_and_every_other_row_is_listed() {
    let rows: Vec<&Row> = Table::global().rows().iter().filter(|r| r.source == Source::Detekt).collect();
    assert!(rows.len() > 50, "{}", rows.len());
    for r in &rows {
        match r.status {
            RowStatus::Verified => assert_ne!(r.evidence, crate::rulesrc::allow::Evidence::None, "{} has no evidence", r.name),
            RowStatus::Unverified | RowStatus::Refused(_) => {}
        }
        assert!(!r.doc.is_empty() || r.status == RowStatus::Unverified, "{} has no doc", r.name);
    }
    let kinds = |k: MemberKind| rows.iter().filter(|r| r.kind == k).count();
    assert!(kinds(MemberKind::Constructor) > 5 && kinds(MemberKind::Static) >= 3 && kinds(MemberKind::Constant) >= 10);
}

#[test]
fn the_api_of_each_generation_is_its_own() {
    let t = Table::global();
    let m = |c: HostClass, name: &str, n: usize, g: ApiGen| t.member(ClassRef::Host(c), name, n, g, &|a, b| a == b).is_some();
    assert!(m(HostClass::Rule, "valueOrDefault", 2, ApiGen::V1) && !m(HostClass::Rule, "valueOrDefault", 2, ApiGen::V2));
    assert!(m(HostClass::Rule, "description", 0, ApiGen::V2) && !m(HostClass::Rule, "description", 0, ApiGen::V1));
    assert!(m(HostClass::CodeSmell, "CodeSmell", 3, ApiGen::V1) && !m(HostClass::CodeSmell, "CodeSmell", 3, ApiGen::V2));
    assert!(m(HostClass::Finding, "Finding", 2, ApiGen::V2) && !m(HostClass::Finding, "Finding", 2, ApiGen::V1));
    assert!(t.top_level("config", 1, ApiGen::V2).is_some() && t.top_level("config", 1, ApiGen::V1).is_some());
}

#[test]
fn the_shim_needs_no_file() {
    // `Interp::new` with no file is what the inventory builds; the shim's rows never need one.
    let program = crate::rulesrc::ir::Program::default();
    let _ = Interp::new(&program, ApiGen::V2, None);
}
