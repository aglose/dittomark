//! detekt `UseDataClass` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/UseDataClass.kt
//! Default options: {"allowVars": false}

use crate::rules::prelude::*;
use crate::sem::ty::Ty;
use crate::sem::Sem;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "UseDataClass",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule {
    allow_vars: bool,
}

fn accessor_is(f: &KtFile, acc: u32, soft: Soft) -> bool {
    let mut t = f.tree.tok_start[acc as usize];
    let end = f.tree.tok_end[acc as usize];
    let mut kids = f.tree.children(acc);
    let mut next_kid = kids.next();
    while t < end {
        if let Some(kid) = next_kid {
            if t >= f.tree.tok_start[kid as usize] {
                let ke = f.tree.tok_end[kid as usize];
                next_kid = kids.next();
                if ke > t {
                    t = ke;
                }
                continue;
            }
        }
        if f.tok(t).soft() == soft {
            return true;
        }
        t += 1;
    }
    false
}

fn has_logic(f: &KtFile, prop: u32) -> bool {
    if f.tree.child(prop, K::PropertyDelegate).is_some() {
        return true;
    }
    for acc in f.tree.children(prop).filter(|&c| f.tree.k(c) == K::PropertyAccessor) {
        if accessor_is(f, acc, Soft::Get) {
            return true;
        }
        if accessor_is(f, acc, Soft::Set) && (f.tree.child(acc, K::Block).is_some() || f.own_token(acc, T::Eq).is_some()) {
            return true;
        }
    }
    false
}

fn is_interface_in_same_file(f: &KtFile, entry: u32) -> bool {
    let Some(tr) = f.tree.child(entry, K::TypeReference) else { return false };
    let mut cur = tr;
    let user = loop {
        let Some(c) = f.tree.children(cur).find(|&c| f.tree.k(c) != K::ModifierList) else { return false };
        match f.tree.k(c) {
            K::NullableType => cur = c,
            K::UserType => break c,
            _ => return false,
        }
    };
    let Some(ref_node) = f.tree.child(user, K::NameRef) else { return false };
    let target = f.text_str(ref_node).trim_matches('`');
    f.tree.children(0).any(|d| {
        f.tree.k(d) == K::Class && is_interface(f, d) && f.name(d).is_some_and(|n| crate::sem::name_str(n) == target)
    })
}

fn is_default_function(cx: &mut Sem, fun: u32, class_ty: Option<&Ty>, ctor_params: &[Ty]) -> bool {
    let f = cx.f;
    let Some(name) = f.name(fun).map(crate::sem::name_str) else { return false };
    if !matches!(name, "hashCode" | "equals" | "toString" | "copy") {
        return false;
    }
    if name != "copy" {
        return true;
    }
    let Some(class_ty) = class_ty else { return false };
    if matches!(class_ty, Ty::Unknown) || ctor_params.iter().any(|t| matches!(t, Ty::Unknown)) {
        return false;
    }
    let ret_ty = match return_type(f, fun) {
        Some(tr) => cx.type_of_ref(tr),
        None => match body_expression(f, fun) {
            Some(e) if body_block(f, fun).is_none() => cx.type_of(e),
            _ => return false,
        },
    };
    if &ret_ty != class_ty {
        return false;
    }
    let mut fun_params = Vec::new();
    for p in value_params(f, fun) {
        let Some(tr) = f.tree.child(p, K::TypeReference) else { return false };
        let pt = cx.type_of_ref(tr);
        if matches!(pt, Ty::Unknown) {
            return false;
        }
        fun_params.push(pt);
    }
    fun_params == ctor_params
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.allow_vars = cfg.bool("allowVars", false);
    }

    fn sem_kinds(&self) -> &'static [K] {
        &[K::Class]
    }

    fn sem_node(&self, cx: &mut Sem, n: u32, out: &mut Sink) {
        let f = cx.f;
        let Some(name_b) = f.name(n) else { return };
        if is_interface(f, n)
            || f.has_modifier(n, Soft::Data)
            || is_enum(f, n)
            || f.has_modifier(n, Soft::Annotation)
            || f.has_modifier(n, Soft::Sealed)
            || f.has_modifier(n, Soft::Inline)
            || f.has_modifier(n, Soft::Value)
            || f.has_modifier(n, Soft::Inner)
            || f.has_modifier(n, Soft::Expect)
            || f.has_modifier(n, Soft::Abstract)
            || f.has_modifier(n, Soft::Open)
        {
            return;
        }
        let primary = f.tree.child(n, K::PrimaryConstructor);
        let secondary: Vec<u32> = f.tree.child(n, K::ClassBody).into_iter().flat_map(|b| f.tree.children(b)).filter(|&c| f.tree.k(c) == K::SecondaryConstructor).collect();
        if primary.is_none_or(|pc| f.has_modifier(pc, Soft::Private)) && secondary.iter().all(|&c| f.has_modifier(c, Soft::Private)) {
            return;
        }
        if let Some(list) = f.tree.child(n, K::SuperTypeList) {
            for e in f.tree.children(list) {
                if !is_interface_in_same_file(f, e) || f.text_str(e).contains(" by") {
                    return;
                }
            }
        }
        let mut properties = Vec::new();
        let mut functions = Vec::new();
        if let Some(body) = f.tree.child(n, K::ClassBody) {
            for c in f.tree.children(body) {
                match f.tree.k(c) {
                    K::Property => properties.push(c),
                    K::Fun => functions.push(c),
                    _ => {}
                }
            }
        }
        let mut ctor_props = Vec::new();
        let mut has_ctor_non_prop = false;
        let mut ctor_param_trs = Vec::new();
        if let Some(pc) = primary {
            for p in value_params(f, pc) {
                let Some(tr) = f.tree.child(p, K::TypeReference) else { return };
                ctor_param_trs.push(tr);
                if f.own_token(p, T::Val).is_some() || f.own_token(p, T::Var).is_some() {
                    ctor_props.push(p);
                } else {
                    has_ctor_non_prop = true;
                }
            }
        }
        if (properties.is_empty() && ctor_props.is_empty()) || has_ctor_non_prop {
            return;
        }
        if properties.iter().any(|&p| has_logic(f, p)) {
            return;
        }
        let contains_vars = properties.iter().any(|&p| f.own_token(p, T::Var).is_some()) || ctor_props.iter().any(|&p| f.own_token(p, T::Var).is_some());
        if self.allow_vars && contains_vars {
            return;
        }
        let has_copy = functions.iter().any(|&fun| f.name(fun).map(crate::sem::name_str) == Some("copy"));
        let ctor_param_tys: Vec<Ty> = if has_copy {
            ctor_param_trs.iter().map(|&tr| cx.type_of_ref(tr)).collect()
        } else {
            Vec::new()
        };
        let class_ty = if has_copy {
            cx.class_fq_of_node(n).map(|fq| cx.self_type(&fq))
        } else {
            None
        };
        if !functions.iter().all(|&fun| is_default_function(cx, fun, class_ty.as_ref(), &ctor_param_tys)) {
            return;
        }
        let name = crate::sem::name_str(name_b);
        out.name(f, n, format!("The class {name} defines no functionality and only holds data. Consider converting it to a data class."));
    }
}

#[cfg(test)]
mod tests {
    use crate::config::Config;
    use crate::engine::Engine;
    use std::path::Path;

    #[test]
    fn options_never_over_report() {
        let Some(classpath) = crate::test_support::classpath_file("use_data_class::options_never_over_report") else { return };
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/types/UseDataClass");
        let mut cfg = Config::new(dir.clone());
        cfg.only = vec!["UseDataClass".to_string()];
        cfg.lint_enabled = false;
        cfg.detekt = crate::yaml::parse(&std::fs::read_to_string(dir.join("config-allow-vars.yml")).unwrap());
        cfg.detekt_defaults = false;
        cfg.read_classpath_file(Path::new(&classpath));
        let expected = crate::oracle::read_detekt(&dir.join("expected-allow-vars.xml"), &dir).unwrap();
        let engine = Engine::new(cfg);
        let run = engine.run();
        let table = crate::oracle::compare(&run, &expected, &|_| true, false);
        let p = &table["UseDataClass"];
        assert!(p.both > 0 && p.extra == 0 && p.same_col == p.both && p.same_msg == p.both && p.missed == 0, "allow-vars: both {} missed {} extra {} {:?}", p.both, p.missed, p.extra, p.extra_examples);
    }
}
