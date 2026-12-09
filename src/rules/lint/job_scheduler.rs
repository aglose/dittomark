//! lint's `JobSchedulerDetector`.
//!
//! Source: lint-checks `com/android/tools/lint/checks/JobSchedulerDetector.java`.
//! Issues:
//! - JobSchedulerService: JobScheduler problems (manifest + kotlin-semantic)
//!
//! Checks `android.app.job.JobInfo.Builder(jobId, service)` constructor calls where the second
//! argument (directly or via last local-variable assignment) is a call taking a class literal
//! (`UClassLiteralExpression`, i.e. `MyService::class` in Kotlin UAST) as its second argument:
//! - if the class extends `android.app.Service` but not `android.app.job.JobService`, reports
//!   that it must extend `android.app.job.JobService`;
//! - otherwise verifies that the service is registered in the manifest with
//!   `android:permission="android.permission.BIND_JOB_SERVICE"`.

use super::foreground_service_permission::{depends_on, mains, CLI};
use super::types::Typed;
use crate::rules::prelude::*;
use crate::sem::ty::{self, Ty};
use crate::sem::infer::Val;
use crate::sem::{Local, SigKind};

pub const IMPLEMENTED: bool = true;

pub static JOB_SCHEDULER_SERVICE: RuleMeta = RuleMeta {
    id: "JobSchedulerService",
    origin: Origin::Lint,
    set: "Correctness",
    default_active: true,
    severity: Severity::Warning,
    default_excludes: &[],
    aliases: &[],
};

pub static ISSUES: &[&RuleMeta] = &[&JOB_SCHEDULER_SERVICE];

/// Issues of this detector that greenlight does not report, with the reason for each.
pub static UNPORTED: &[(&str, &str)] = &[];

const JOB_INFO_BUILDER: &str = "android.app.job.JobInfo.Builder";
const CLASS_SERVICE: &str = "android.app.Service";
const CLASS_JOB_SERVICE: &str = "android.app.job.JobService";
const PERM_BIND_JOB_SERVICE: &[u8] = b"android.permission.BIND_JOB_SERVICE";

/// Manifest contains `<application>`: marks the project/module as having a manifest with `<application>`.
const HAS_APPLICATION: u16 = 1;
/// `<service>` in `<application>`: `a` = resolved FQ class name (`$` normalized to `.`), `n` = 1 if BIND_JOB_SERVICE permission declared.
const MANIFEST_SERVICE: u16 = 2;
/// JobInfo.Builder service class literal reference needing manifest check: `a` = FQ class name, `n` = 1 if project class.
const JOB_REF: u16 = 3;

#[derive(Default)]
pub struct Check;

fn resolve_manifest_class(pkg: &str, raw: &str) -> Option<String> {
    let name = raw.trim();
    if name.is_empty() {
        return None;
    }
    let resolved = if let Some(rest) = name.strip_prefix('.') {
        if pkg.is_empty() {
            return None;
        }
        format!("{pkg}.{rest}")
    } else if name.contains('.') {
        name.to_string()
    } else if !pkg.is_empty() {
        format!("{pkg}.{name}")
    } else {
        return None;
    };
    Some(resolved.replace('$', "."))
}

/// Find the enclosing function/initializer/accessor scope of `node`.
fn enclosing_body_owner(f: &KtFile, node: u32) -> Option<u32> {
    let tree = f.tree;
    let mut cur = tree.parent_of(node);
    while let Some(p) = cur {
        if matches!(
            tree.k(p),
            K::Fun | K::PropertyAccessor | K::ClassInitializer | K::SecondaryConstructor
        ) {
            return Some(p);
        }
        cur = tree.parent_of(p);
    }
    None
}

/// Approximate `UastLintUtils.findLastAssignment` for a local variable `var_name` referenced at `at`.
fn find_last_local_assignment(cx: &mut Typed, at: u32) -> Option<u32> {
    let f = cx.f;
    let tree = f.tree;
    let name_bytes = f.text(at);
    let name_str = f.text_str(at).trim_matches('`');
    let Val::Local(local) = cx.sem.resolve_value(at, name_bytes) else {
        return None;
    };
    let decl_node = match local {
        Local::Var(n) | Local::CtorParam(n) => n,
        _ => return None,
    };
    let at_off = f.span(at).0;
    let mut last_expr = if tree.k(decl_node) == K::Property {
        initializer(f, decl_node)
    } else {
        None
    };

    let scope = enclosing_body_owner(f, at)?;
    let decl_off = f.span(decl_node).0;
    for n in scope + 1..tree.end[scope as usize] {
        if tree.k(n) != K::Binary {
            continue;
        }
        let n_off = f.span(n).0;
        if n_off <= decl_off || n_off >= at_off {
            continue;
        }
        if f.op_kind(n) != T::Eq {
            continue;
        }
        let Some(lhs) = tree.first_child(n) else { continue };
        let lhs = deparenthesize(f, lhs);
        if tree.k(lhs) == K::NameRef && f.text_str(lhs).trim_matches('`') == name_str {
            if let Some(rhs) = tree.last_child(n).filter(|&r| r != lhs) {
                last_expr = Some(rhs);
            }
        }
    }
    last_expr
}

/// Extract `(inner_call, location_node)` from a call or qualified call expression.
fn unwrap_call(f: &KtFile, expr: u32) -> Option<(u32, u32)> {
    let tree = f.tree;
    match tree.k(expr) {
        K::Call => Some((expr, expr)),
        K::DotQualified | K::SafeQualified => {
            let sel = tree.last_child(expr)?;
            if tree.k(sel) == K::Call {
                Some((sel, expr))
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Resolve the class FQ referenced by a `K::ClassLiteral` (`Foo::class`).
fn resolve_class_literal_fq(cx: &mut Typed, cls_lit: u32) -> Option<String> {
    let t = cx.sem.type_of(cls_lit);
    if let Ty::Class { fq, args, .. } = &t {
        if (&**fq == "kotlin.reflect.KClass" || &**fq == "java.lang.Class") && args.len() == 1 {
            if let Some(inner_fq) = ty::fq_of(&args[0].ty) {
                return Some(inner_fq.to_string());
            }
        }
    }
    // Fallback: resolve the LHS text directly in this node's context.
    let lhs = cx.f.tree.first_child(cls_lit)?;
    let lhs_text = cx.f.text_str(lhs).trim();
    let ctx = cx.sem.node_ctx(cls_lit);
    let resolved = cx.sem.resolve_text(lhs_text, &ctx);
    ty::fq_of(&resolved).map(str::to_string)
}

fn manifest_module_matches(p: &Project, main_mod: u32, manifest_file: u32) -> bool {
    if main_mod == CLI {
        return true;
    }
    if p.in_test_sources(manifest_file) {
        return false;
    }
    let m = p.module(manifest_file);
    m == main_mod || depends_on(p, main_mod, m)
}

impl LintCheck for Check {
    fn issues(&self) -> &'static [&'static RuleMeta] {
        ISSUES
    }

    fn xml_kinds(&self) -> &'static [XmlKind] {
        &[XmlKind::Manifest]
    }

    fn wants_xml_file(&self) -> bool {
        true
    }

    fn xml_file(&self, f: &XmlFile, out: &mut Sink) {
        let Some(root) = f.root() else { return };
        let pkg = f
            .attr(root, b"package")
            .map(|a| String::from_utf8_lossy(&f.value(a)).into_owned())
            .unwrap_or_default();
        let Some(app) = f.children(root).find(|&c| f.name(c) == b"application") else {
            return;
        };
        out.fact(HAS_APPLICATION, app, f.elem(app).start, b"", b"", b"", 0);
        for svc in f.children(app) {
            if f.name(svc) != b"service" {
                continue;
            }
            let Some(name_attr) = f.attr_uri(svc, ANDROID_URI, b"name") else { continue };
            let raw = f.value(name_attr);
            let raw_str = String::from_utf8_lossy(&raw);
            let Some(fq) = resolve_manifest_class(&pkg, &raw_str) else { continue };
            let has_perm = f
                .attr_uri(svc, ANDROID_URI, b"permission")
                .is_some_and(|a| f.value(a).as_ref() == PERM_BIND_JOB_SERVICE);
            out.fact(
                MANIFEST_SERVICE,
                svc,
                f.elem(svc).start,
                fq.as_bytes(),
                b"",
                b"",
                u64::from(has_perm),
            );
        }
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Call]
    }

    fn sem_node(&self, cx: &mut Typed, call: u32, out: &mut Sink) {
        let f = cx.f;
        let tree = f.tree;
        let Some(callee_name) = tree
            .first_child(call)
            .filter(|&c| tree.k(c) == K::NameRef)
            .map(|c| f.text_str(c).trim_matches('`'))
        else {
            return;
        };
        if callee_name != "Builder" {
            return;
        }

        let Ok(callees) = cx.callees(call) else { return };
        if callees.is_empty()
            || !callees
                .iter()
                .all(|c| c.sig.kind == SigKind::Ctor && &*c.sig.owner == JOB_INFO_BUILDER)
        {
            return;
        }

        // Get the second argument (jobService: ComponentName).
        let arg1 = if let Some(mapped) = cx.arguments(call, &callees[0]) {
            mapped.into_iter().find(|&(_, idx)| idx == 1).map(|(e, _)| e)
        } else {
            value_args(f, call).nth(1).and_then(|a| arg_expression(f, a))
        };
        let Some(mut arg) = arg1 else { return };
        arg = deparenthesize(f, arg);

        if tree.k(arg) == K::NameRef {
            if let Some(assigned) = find_last_local_assignment(cx, arg) {
                arg = deparenthesize(f, assigned);
            }
        }

        let Some((inner_call, arg_loc_node)) = unwrap_call(f, arg) else { return };
        let Some(cls_arg_raw) = value_args(f, inner_call)
            .nth(1)
            .and_then(|a| arg_expression(f, a))
        else {
            return;
        };
        let cls_lit = deparenthesize(f, cls_arg_raw);
        if tree.k(cls_lit) != K::ClassLiteral {
            return;
        }

        let Some(fq) = resolve_class_literal_fq(cx, cls_lit) else { return };
        let simple = fq.rsplit('.').next().unwrap_or(&fq);

        if cx.is_subclass_of(&fq, CLASS_SERVICE) && !cx.is_subclass_of(&fq, CLASS_JOB_SERVICE) {
            out.report(
                &JOB_SCHEDULER_SERVICE,
                arg_loc_node,
                f.span(arg_loc_node).0,
                format!("Scheduled job class {simple} must extend `android.app.job.JobService`"),
            );
            return;
        }

        let is_project_class = cx.sem.w.classifier(&fq).is_some();
        out.fact(
            JOB_REF,
            cls_lit,
            f.span(cls_lit).0,
            fq.as_bytes(),
            b"",
            b"",
            u64::from(is_project_class),
        );
    }

    fn wants_project(&self) -> bool {
        true
    }

    fn finish(&self, p: &Project, out: &mut ProjectSink) {
        if !out.is_enabled(&JOB_SCHEDULER_SERVICE) {
            return;
        }
        let refs = p.own(JOB_REF);
        if refs.is_empty() {
            return;
        }
        let apps = p.own(HAS_APPLICATION);
        if apps.is_empty() {
            return;
        }
        let services = p.own(MANIFEST_SERVICE);
        let gradle = !p.modules.is_empty();

        for job_ref in refs {
            let fq = p.str(job_ref.a);
            let is_project_class = job_ref.n != 0;
            let main_mods = mains(p, job_ref.file);
            let main_mod = main_mods[0];

            // Must have an `<application>` tag in the relevant manifest(s).
            if !apps.iter().any(|a| manifest_module_matches(p, main_mod, a.file)) {
                continue;
            }

            let matched: Vec<&Fact> = services
                .iter()
                .filter(|s| manifest_module_matches(p, main_mod, s.file) && p.str(s.a) == fq)
                .collect();

            if !matched.is_empty() {
                // If any matching registration has BIND_JOB_SERVICE, OK; else report missing permission.
                if !matched.iter().any(|s| s.n != 0) {
                    out.report(
                        &JOB_SCHEDULER_SERVICE,
                        job_ref,
                        "The manifest registration for this service does not declare `android:permission=\"android.permission.BIND_JOB_SERVICE\"`",
                    );
                }
            } else if !gradle || is_project_class {
                // In Gradle projects, skip "not found" for library classes whose `<service>` may live in an AAR manifest.
                out.report(
                    &JOB_SCHEDULER_SERVICE,
                    job_ref,
                    "Did not find a manifest registration for this service",
                );
            }
        }
    }
}
