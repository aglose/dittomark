//! detekt `IgnoredJavaDefaultMethod` (potential-bugs).
//!
//! detekt source: detekt-rules-potential-bugs/src/main/kotlin/dev/detekt/rules/potentialbugs/IgnoredJavaDefaultMethod.kt
//! Default options: {}
//!
//! A rule of the second pass. Reports `DelegatedSuperTypeEntry` (`Foo by delegate`) when the
//! delegated interface has a Java-declared interface ancestor whose public non-abstract (default)
//! methods are not overridden by the class/object or a Kotlin sub-interface.
//!
//! Because Kotlin's compiler injects `@EnhancedNullability` into rendered parameter types of
//! certain JDK collection/iterator/stream/optional methods that class files do not record, we stay
//! conservatively silent on interfaces whose ignored methods depend on those JDK enhancements.

use crate::classpath as cp;
use crate::rules::prelude::*;
use crate::sem::fx::FxSet;
use crate::sem::stub::{flag, DeclKind};
use crate::sem::ty::{self, subst, Env, Null, Ty};
use crate::sem::{name_str, Cls, Sem, Sig};
use std::sync::Arc;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "IgnoredJavaDefaultMethod",
    origin: Origin::Detekt,
    set: "potential-bugs",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

fn env_of(cx: &mut Sem, t: &Ty) -> Env {
    let Ty::Class { fq, args, .. } = t else { return Vec::new() };
    if args.is_empty() {
        return Vec::new();
    }
    let Some(c) = cx.class(fq) else { return Vec::new() };
    cx.class_tparams(&c).into_iter().map(Arc::from).zip(args.iter().map(|a| a.ty.clone())).collect()
}

fn type_name(t: &Ty) -> Option<String> {
    match t {
        Ty::Unknown => None,
        Ty::Param { name, null } => {
            if *null != Null::Platform && *null != Null::NotNull {
                return None;
            }
            Some(name.to_string())
        }
        Ty::Class { fq, args, .. } => {
            let short = fq.rsplit('.').next().unwrap_or(fq);
            if args.is_empty() {
                Some(short.to_string())
            } else {
                let mut parts = Vec::with_capacity(args.len());
                for a in args {
                    if a.variance == ty::Variance::Star {
                        parts.push("*".to_string());
                    } else {
                        parts.push(type_name(&a.ty)?);
                    }
                }
                Some(format!("{short}<{}>", parts.join(", ")))
            }
        }
    }
}

fn sig_key(name: &str, params: &[Ty]) -> Option<(String, Vec<String>)> {
    let mut ps = Vec::with_capacity(params.len());
    for p in params {
        ps.push(type_name(p)?);
    }
    Some((name.to_string(), ps))
}

fn format_signature(name: &str, params: &[(Ty, bool)]) -> Option<String> {
    let mut ps = Vec::with_capacity(params.len());
    for (p, vararg) in params {
        let tn = type_name(p)?;
        if *vararg {
            ps.push(format!("vararg {tn}"));
        } else {
            ps.push(tn);
        }
    }
    Some(format!("{name}({})", ps.join(", ")))
}

/// JDK interfaces for which K2's `SignatureEnhancement` / `PredefinedEnhancementInfoKt` injects
/// `@EnhancedNullability` or `& Any` into method parameter types (not stored in class files).
fn is_predefined_enhanced_jdk(fq: &str) -> bool {
    matches!(
        fq,
        "java.util.Collection"
            | "java.util.List"
            | "java.util.Set"
            | "java.util.Map"
            | "java.util.Map.Entry"
            | "java.util.Iterator"
            | "java.util.ListIterator"
            | "java.util.Queue"
            | "java.util.Deque"
            | "java.util.SequencedCollection"
            | "java.util.SequencedSet"
            | "java.util.SequencedMap"
            | "java.util.Optional"
            | "java.util.Spliterator"
    ) || fq.starts_with("java.util.stream.")
}

fn has_java_declared_ancestor(cx: &mut Sem, iface_fq: &str) -> Option<bool> {
    let lin = cx.lin(iface_fq);
    if !lin.complete {
        return None;
    }
    for item in &lin.items {
        let Some(fq) = ty::fq_of(item) else { continue };
        match cx.class(fq) {
            Some(Cls::Lib(l)) if l.kind == cp::ClassKind::Interface && l.origin == cp::Origin::Java => return Some(true),
            Some(_) => {}
            None => return None,
        }
    }
    Some(false)
}

/// Methods declared directly in `class_or_obj`'s `ClassBody` or inherited from its non-delegated
/// supertypes (each keyed by `(name, rendered param types)`, plus `(name, arity)` fallback when a
/// parameter type in the body cannot be resolved).
struct ClassImpls {
    exact: FxSet<(String, Vec<String>)>,
    by_arity: FxSet<(String, usize)>,
}

fn collect_non_delegated_impls(cx: &mut Sem, class_or_obj: u32, delegated_entries: &[u32]) -> Option<ClassImpls> {
    let f = cx.f;
    let mut exact = FxSet::default();
    let mut by_arity = FxSet::default();

    if let Some(body) = f.tree.child(class_or_obj, K::ClassBody) {
        for c in f.tree.children(body) {
            if f.tree.k(c) != K::Fun {
                continue;
            }
            let Some(nm) = f.name(c) else { continue };
            let name = name_str(nm).to_string();
            let params: Vec<u32> = value_params(f, c).collect();
            let mut ptys = Vec::with_capacity(params.len());
            let mut ok = true;
            for p in &params {
                if let Some(tr) = f.tree.child(*p, K::TypeReference) {
                    let t = cx.type_of_ref(tr);
                    if let Some(tn) = type_name(&t) {
                        ptys.push(tn);
                    } else {
                        ok = false;
                        break;
                    }
                } else {
                    ok = false;
                    break;
                }
            }
            if ok {
                exact.insert((name, ptys));
            } else {
                by_arity.insert((name, params.len()));
            }
        }
    }

    if let Some(list) = f.tree.child(class_or_obj, K::SuperTypeList) {
        for entry in f.tree.children(list) {
            if delegated_entries.contains(&entry) {
                continue;
            }
            let Some(tr) = f.tree.child(entry, K::TypeReference) else { continue };
            let ty = cx.type_of_ref(tr);
            let Ty::Class { fq, .. } = &ty else { return None };
            let lin = cx.lin(fq);
            if !lin.complete {
                return None;
            }
            for item in &lin.items {
                let Ty::Class { fq: ifq, .. } = item else { continue };
                if &**ifq == "kotlin.Any" {
                    continue;
                }
                let env = env_of(cx, item);
                match cx.class(ifq) {
                    Some(Cls::Proj(id)) => {
                        let fsd = &cx.w.files[id.0 as usize];
                        let is_iface = fsd.decls[id.1 as usize].kind == DeclKind::Interface;
                        let kids: Vec<u32> = fsd.decls[id.1 as usize]
                            .children
                            .iter()
                            .copied()
                            .filter(|&k| fsd.decls[k as usize].kind == DeclKind::Fun)
                            .collect();
                        for k in kids {
                            let s = cx.proj_sig((id.0, k));
                            if is_iface && s.flags & flag::ABSTRACT != 0 {
                                continue;
                            }
                            let ptys: Vec<Ty> = s.params.iter().map(|p| subst(&p.ty, &env)).collect();
                            if let Some(key) = sig_key(&s.name, &ptys) {
                                exact.insert(key);
                            } else {
                                by_arity.insert((s.name.to_string(), s.params.len()));
                            }
                        }
                    }
                    Some(Cls::Lib(l)) => {
                        let is_iface = l.kind == cp::ClassKind::Interface;
                        for m in &l.members {
                            if m.kind != cp::CallableKind::Fun || m.flags & cp::callable_flags::STATIC != 0 {
                                continue;
                            }
                            if is_iface && m.flags & cp::callable_flags::ABSTRACT != 0 {
                                continue;
                            }
                            let ptys: Vec<Ty> = m.params.iter().map(|p| subst(&p.ty, &env)).collect();
                            if let Some(key) = sig_key(&m.name, &ptys) {
                                exact.insert(key);
                            } else {
                                by_arity.insert((m.name.to_string(), m.params.len()));
                            }
                        }
                    }
                    None => return None,
                }
            }
        }
    }

    Some(ClassImpls { exact, by_arity })
}

fn project_iface_methods(cx: &mut Sem, id: crate::sem::stub::DeclId, env: &Env) -> Option<Vec<Sig>> {
    let kids: Vec<u32> = {
        let fsd = &cx.w.files[id.0 as usize];
        fsd.decls[id.1 as usize]
            .children
            .iter()
            .copied()
            .filter(|&k| fsd.decls[k as usize].kind == DeclKind::Fun)
            .collect()
    };
    let mut out = Vec::with_capacity(kids.len());
    for k in kids {
        let mut s = (*cx.proj_sig((id.0, k))).clone();
        for p in &mut s.params {
            p.ty = subst(&p.ty, env);
        }
        out.push(s);
    }
    Some(out)
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Class, K::ObjectDeclaration]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        let Some(super_list) = f.tree.child(n, K::SuperTypeList) else { return };
        let delegated: Vec<u32> = f.tree.children(super_list).filter(|&c| f.tree.k(c) == K::DelegatedSuperTypeEntry).collect();
        if delegated.is_empty() {
            return;
        }

        let mut java_delegates: Vec<(u32, String, String)> = Vec::new();
        for &entry in &delegated {
            let Some(tr) = f.tree.child(entry, K::TypeReference) else { continue };
            let Ty::Class { fq, .. } = cx.type_of_ref(tr) else { continue };
            let is_iface = match cx.class(&fq) {
                Some(Cls::Proj(id)) => cx.w.decl(id).kind == DeclKind::Interface,
                Some(Cls::Lib(l)) => l.kind == cp::ClassKind::Interface,
                None => continue,
            };
            if !is_iface {
                continue;
            }
            if has_java_declared_ancestor(cx, &fq) == Some(true) {
                let short = fq.rsplit('.').next().unwrap_or(&fq).to_string();
                java_delegates.push((entry, fq.to_string(), short));
            }
        }
        if java_delegates.is_empty() {
            return;
        }

        let Some(impls) = collect_non_delegated_impls(cx, n, &delegated) else { return };

        for (entry, iface_fq, short_name) in java_delegates {
            let lin = cx.lin(&iface_fq);
            if !lin.complete {
                continue;
            }
            let mut seen: FxSet<(String, Vec<String>)> = FxSet::default();
            let mut rendered: Vec<String> = Vec::new();
            let mut uncertain = false;

            for item in &lin.items {
                let Ty::Class { fq: ifq, .. } = item else {
                    uncertain = true;
                    break;
                };
                if &**ifq == "kotlin.Any" {
                    continue;
                }
                let env = env_of(cx, item);
                match cx.class(ifq) {
                    Some(Cls::Proj(id)) => {
                        let Some(sigs) = project_iface_methods(cx, id, &env) else {
                            uncertain = true;
                            break;
                        };
                        for s in sigs {
                            if s.flags & flag::STATIC != 0 {
                                continue;
                            }
                            let ptys: Vec<Ty> = s.params.iter().map(|p| p.ty.clone()).collect();
                            let Some(key) = sig_key(&s.name, &ptys) else {
                                uncertain = true;
                                break;
                            };
                            seen.insert(key);
                        }
                    }
                    Some(Cls::Lib(l)) => {
                        if l.origin != cp::Origin::Java {
                            for m in &l.members {
                                if m.kind != cp::CallableKind::Fun || m.flags & cp::callable_flags::STATIC != 0 {
                                    continue;
                                }
                                let ptys: Vec<Ty> = m.params.iter().map(|p| subst(&p.ty, &env)).collect();
                                let Some(key) = sig_key(&m.name, &ptys) else {
                                    uncertain = true;
                                    break;
                                };
                                seen.insert(key);
                            }
                        } else {
                            let enhanced_owner = is_predefined_enhanced_jdk(&l.fq);
                            for m in &l.members {
                                if m.kind != cp::CallableKind::Fun || m.flags & cp::callable_flags::STATIC != 0 {
                                    continue;
                                }
                                let ptys: Vec<(Ty, bool)> = m.params.iter().map(|p| (subst(&p.ty, &env), p.vararg)).collect();
                                let plain_ptys: Vec<Ty> = ptys.iter().map(|(t, _)| t.clone()).collect();
                                let Some(key) = sig_key(&m.name, &plain_ptys) else {
                                    uncertain = true;
                                    break;
                                };
                                if !seen.insert(key.clone()) {
                                    continue;
                                }
                                if m.flags & cp::callable_flags::ABSTRACT != 0 || m.flags & cp::callable_flags::PUBLIC == 0 {
                                    continue;
                                }
                                if impls.exact.contains(&key) || impls.by_arity.contains(&(m.name.to_string(), m.params.len())) {
                                    continue;
                                }
                                if enhanced_owner && !m.params.is_empty() {
                                    uncertain = true;
                                    break;
                                }
                                let Some(sig_str) = format_signature(&m.name, &ptys) else {
                                    uncertain = true;
                                    break;
                                };
                                rendered.push(sig_str);
                            }
                        }
                    }
                    None => {
                        uncertain = true;
                        break;
                    }
                }
                if uncertain {
                    break;
                }
            }

            if uncertain || rendered.is_empty() {
                continue;
            }
            // If two distinct methods collide on short signature, detekt falls back to
            // FQN `declarationOf`; stay silent rather than risking a message mismatch.
            let unique: FxSet<&str> = rendered.iter().map(String::as_str).collect();
            if unique.len() != rendered.len() {
                continue;
            }
            rendered.sort();
            let single = rendered.len() == 1;
            let method_word = if single { "method" } else { "methods" };
            let pronoun = if single { "it" } else { "them" };
            let list = rendered.iter().map(|s| format!("`{s}`")).collect::<Vec<_>>().join(", ");
            out.node(
                f,
                entry,
                format!("Delegating to `{short_name}` ignores what the delegate does for the default {method_word} {list}. Override {pronoun} to delegate explicitly."),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::config::Config;
    use crate::engine::Engine;
    use std::path::Path;

    #[test]
    fn enhanced_jdk_interfaces_do_not_over_report() {
        let Some(classpath) = crate::test_support::classpath_file("ignored_java_default_method::enhanced_jdk_interfaces_do_not_over_report") else { return };
        let dir = std::env::temp_dir().join(format!("greenlight-ignored-java-default-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("Cases.kt"),
            "class ListWrap(d: java.util.List<String>) : java.util.List<String> by d\nclass MapWrap(d: java.util.Map<String, Int>) : java.util.Map<String, Int> by d\n",
        )
        .unwrap();
        let mut cfg = Config::new(dir.clone());
        cfg.only = vec!["IgnoredJavaDefaultMethod".to_string()];
        cfg.lint_enabled = false;
        cfg.detekt_all_rules = true;
        cfg.read_classpath_file(Path::new(&classpath));
        let engine = Engine::new(cfg);
        let run = engine.run();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(run.findings.is_empty(), "expected conservative silence, got {:?}", run.findings);
    }
}
