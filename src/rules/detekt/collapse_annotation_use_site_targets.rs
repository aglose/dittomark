//! detekt `CollapseAnnotationUseSiteTargets` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/CollapseAnnotationUseSiteTargets.kt
//! Default options: {}

use crate::classpath::{self as cp, AnnValue};
use crate::kotlin::KtWorkspace;
use crate::rules::prelude::*;
use crate::sem::infer::Val;
use crate::sem::stub::DeclId;
use crate::sem::ty::Ty;
use crate::sem::{Cls, Local, Sem};
use std::collections::{BTreeSet, HashMap};

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "CollapseAnnotationUseSiteTargets",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum SiteTarget {
    Property,
    Field,
    PropertyGetter,
    ConstructorParameter,
    SetterParameter,
    PropertySetter,
    Receiver,
    Delegate,
    File,
    All,
}

fn use_site_target(f: &KtFile, entry: u32) -> Option<SiteTarget> {
    let holder = match f.tree.parent_of(entry) {
        Some(p) if f.tree.k(p) == K::Annotation => p,
        _ => entry,
    };
    let colon = f.own_token(holder, T::Colon)?;
    if colon == 0 {
        return None;
    }
    let ident_tok = colon - 1;
    let tok_range = f.tok_range(holder);
    if ident_tok < tok_range.start || ident_tok >= tok_range.end {
        return None;
    }
    match f.tok_text(ident_tok) {
        b"property" => Some(SiteTarget::Property),
        b"field" => Some(SiteTarget::Field),
        b"get" => Some(SiteTarget::PropertyGetter),
        b"param" => Some(SiteTarget::ConstructorParameter),
        b"setparam" => Some(SiteTarget::SetterParameter),
        b"set" => Some(SiteTarget::PropertySetter),
        b"receiver" => Some(SiteTarget::Receiver),
        b"delegate" => Some(SiteTarget::Delegate),
        b"file" => Some(SiteTarget::File),
        b"all" => Some(SiteTarget::All),
        _ => None,
    }
}

fn is_in_jvm_record(cx: &mut Sem, decl: u32) -> bool {
    let f = cx.f;
    let Some(owner) = f.tree.ancestor(decl, &[K::Class, K::ObjectDeclaration]) else { return false };
    for entry in f.annotations(owner) {
        if let Some(tr) = f.tree.child(entry, K::TypeReference) {
            if matches!(cx.type_of_ref(tr), Ty::Class { ref fq, .. } if &**fq == "kotlin.jvm.JvmRecord") {
                return true;
            }
        }
    }
    false
}

/// Returns `Some(true/false)` for whether the property/parameter has a backing field, or `None` if unknown.
fn has_backing_field(cx: &mut Sem, decl: u32, is_ctor_param: bool) -> Option<bool> {
    let f = cx.f;
    if is_ctor_param {
        return Some(true);
    }
    if f.has_modifier(decl, Soft::Abstract) || f.has_modifier(decl, Soft::Expect) {
        return Some(false);
    }
    if let Some(body) = f.tree.parent_of(decl).filter(|&p| f.tree.k(p) == K::ClassBody) {
        if let Some(owner) = f.tree.parent_of(body) {
            if f.tree.k(owner) == K::Class && is_interface(f, owner) {
                return Some(false);
            }
        }
    }
    if initializer(f, decl).is_some() || f.has_modifier(decl, Soft::Lateinit) {
        return Some(true);
    }
    let accessors: Vec<u32> = f.tree.children(decl).filter(|&c| f.tree.k(c) == K::PropertyAccessor).collect();
    if accessors.is_empty() {
        return Some(true);
    }
    let has_getter = accessors.iter().any(|&a| f.own_token(a, T::Ident).is_some_and(|t| f.tok_text(t) == b"get"));
    let has_setter = accessors.iter().any(|&a| f.own_token(a, T::Ident).is_some_and(|t| f.tok_text(t) == b"set"));
    let is_var = f.own_token(decl, T::Var).is_some();
    if is_var && (!has_getter || !has_setter) {
        return Some(true);
    }
    // Both accessors custom (or `val` with custom getter): backing field exists iff `field` is referenced.
    for &acc in &accessors {
        for d in f.tree.descendants(acc) {
            if f.tree.k(d) == K::NameRef && f.text(d) == b"field" {
                if matches!(cx.resolve_value(d, b"field"), Val::Local(Local::Field)) {
                    return Some(true);
                }
            }
        }
    }
    Some(false)
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum KotlinTarget {
    Property,
    Field,
    PropertyGetter,
    ValueParameter,
}

fn target_from_name(name: &str) -> Option<KotlinTarget> {
    match name {
        "PROPERTY" => Some(KotlinTarget::Property),
        "FIELD" => Some(KotlinTarget::Field),
        "PROPERTY_GETTER" => Some(KotlinTarget::PropertyGetter),
        "VALUE_PARAMETER" => Some(KotlinTarget::ValueParameter),
        _ => None,
    }
}

fn default_kotlin_targets() -> BTreeSet<KotlinTarget> {
    [KotlinTarget::Property, KotlinTarget::Field, KotlinTarget::PropertyGetter, KotlinTarget::ValueParameter].into_iter().collect()
}

fn proj_annotation_targets(cx: &mut Sem, id: DeclId) -> Option<BTreeSet<KotlinTarget>> {
    let fs = &cx.w.files[id.0 as usize];
    let decl_node = fs.decls[id.1 as usize].node;
    let ctx = cx.decl_ctx(id, false);
    let mut ws = KtWorkspace::default();
    let other_src;
    let other_file;
    let f = if fs.file == cx.fs.file {
        cx.f
    } else {
        other_src = fs.src.clone();
        ws.parse(&other_src);
        other_file = KtFile::new("", &other_src, &ws.lexed, &ws.tree);
        &other_file
    };
    if decl_node >= f.tree.len() {
        return None;
    }
    for entry in f.annotations(decl_node) {
        let Some(tr) = f.tree.child(entry, K::TypeReference) else { return None };
        let ty = cx.resolve_text(f.text_str(tr), &ctx);
        let Ty::Class { fq, .. } = ty else { return None };
        if &*fq != "kotlin.annotation.Target" && &*fq != "java.lang.annotation.Target" {
            continue;
        }
        if &*fq == "java.lang.annotation.Target" {
            return None;
        }
        let mut set = BTreeSet::new();
        for arg in value_args(f, entry) {
            let Some(expr) = arg_expression(f, arg) else { return None };
            let name = match f.tree.k(expr) {
                K::DotQualified => {
                    let Some((recv, sel)) = qualified_parts(f, expr) else { return None };
                    if f.tree.k(sel) != K::NameRef {
                        return None;
                    }
                    let r_text = f.text_str(recv);
                    if r_text != "AnnotationTarget" && r_text != "kotlin.annotation.AnnotationTarget" {
                        return None;
                    }
                    f.text_str(sel)
                }
                K::NameRef => f.text_str(expr),
                _ => return None,
            };
            if let Some(kt) = target_from_name(name) {
                set.insert(kt);
            }
        }
        return Some(set);
    }
    Some(default_kotlin_targets())
}

fn annotation_applicable_targets(cx: &mut Sem, fq: &str) -> Option<BTreeSet<KotlinTarget>> {
    match cx.class(fq)? {
        Cls::Proj(id) => proj_annotation_targets(cx, id),
        Cls::Lib(l) => {
            if l.origin != cp::Origin::Kotlin {
                return None;
            }
            let anns = cx.w.cp.class_anns(fq)?;
            for ann in &anns.anns {
                if &*ann.fq == "kotlin.annotation.Target" {
                    let mut set = BTreeSet::new();
                    let val = ann.value("allowedTargets").or_else(|| ann.values.first().map(|(_, v)| v))?;
                    let AnnValue::Array(items) = val else { return None };
                    for item in items {
                        let AnnValue::Enum(enum_fq, entry) = item else { return None };
                        if &**enum_fq != "kotlin.annotation.AnnotationTarget" {
                            return None;
                        }
                        if let Some(kt) = target_from_name(entry) {
                            set.insert(kt);
                        }
                    }
                    return Some(set);
                }
            }
            Some(default_kotlin_targets())
        }
    }
}

fn propagated_targets(applicable: &BTreeSet<KotlinTarget>, has_field: bool, has_getter: bool, is_ctor_param: bool, is_var: bool) -> BTreeSet<SiteTarget> {
    let mut out = BTreeSet::new();
    if applicable.contains(&KotlinTarget::Property) {
        out.insert(SiteTarget::Property);
    }
    if applicable.contains(&KotlinTarget::Field) && has_field {
        out.insert(SiteTarget::Field);
    }
    if applicable.contains(&KotlinTarget::PropertyGetter) && has_getter {
        out.insert(SiteTarget::PropertyGetter);
    }
    if applicable.contains(&KotlinTarget::ValueParameter) && is_ctor_param {
        out.insert(SiteTarget::ConstructorParameter);
    }
    if applicable.contains(&KotlinTarget::ValueParameter) && is_var {
        out.insert(SiteTarget::SetterParameter);
    }
    out
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Property, K::ValueParameter]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        let (is_ctor_param, is_var) = match f.tree.k(n) {
            K::Property => {
                if is_local(f, n) || f.tree.child(n, K::PropertyDelegate).is_some() {
                    return;
                }
                (false, f.own_token(n, T::Var).is_some())
            }
            K::ValueParameter => {
                if f.own_token(n, T::Val).is_none() && f.own_token(n, T::Var).is_none() {
                    return;
                }
                let in_pc = f.tree.parent_of(n).and_then(|p| f.tree.parent_of(p)).is_some_and(|pc| f.tree.k(pc) == K::PrimaryConstructor);
                if !in_pc {
                    return;
                }
                (true, f.own_token(n, T::Var).is_some())
            }
            _ => return,
        };
        let entries: Vec<u32> = f.annotations(n).collect();
        if entries.len() < 2 || is_in_jvm_record(cx, n) {
            return;
        }
        let Some(has_field) = has_backing_field(cx, n, is_ctor_param) else { return };
        let has_getter = true;

        struct Resolved {
            entry: u32,
            fq: String,
            short: String,
            args: String,
            target: Option<SiteTarget>,
        }
        let mut resolved = Vec::new();
        for entry in entries {
            let Some(tr) = f.tree.child(entry, K::TypeReference) else { continue };
            let Ty::Class { fq, .. } = cx.type_of_ref(tr) else { continue };
            let short = fq.rsplit('.').next().unwrap_or(&fq).to_string();
            let args = f.tree.child(entry, K::ValueArgumentList).map(|l| f.text_str(l).to_string()).unwrap_or_default();
            let target = use_site_target(f, entry);
            resolved.push(Resolved { entry, fq: fq.to_string(), short, args, target });
        }

        // Preserve first-seen group order (LinkedHashMap in detekt).
        let mut order: Vec<(String, String)> = Vec::new();
        let mut groups: HashMap<(String, String), Vec<Resolved>> = HashMap::new();
        for r in resolved {
            let key = (r.fq.clone(), r.args.clone());
            if !groups.contains_key(&key) {
                order.push(key.clone());
            }
            groups.entry(key).or_default().push(r);
        }

        for key in order {
            let group = &groups[&key];
            if group.len() < 2 {
                continue;
            }
            let Some(applicable) = annotation_applicable_targets(cx, &key.0) else { continue };
            let expected = propagated_targets(&applicable, has_field, has_getter, is_ctor_param, is_var);
            if expected.len() <= 1 {
                continue;
            }
            let mut explicit = BTreeSet::new();
            let mut all_have_target = true;
            for r in group {
                match r.target {
                    Some(t) => {
                        explicit.insert(t);
                    }
                    None => {
                        all_have_target = false;
                        break;
                    }
                }
            }
            if !all_have_target || explicit.len() != group.len() || explicit != expected {
                continue;
            }
            let first = &group[0];
            let short = &first.short;
            out.node(
                f,
                first.entry,
                format!("Annotation `{short}` manually targets every applicable property site. Replace these annotations with `@all:{short}`."),
            );
        }
    }
}
