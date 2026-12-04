//! detekt `LateinitUsage` (potential-bugs).
//!
//! detekt source: detekt-rules-potential-bugs/src/main/kotlin/dev/detekt/rules/potentialbugs/LateinitUsage.kt
//! Default options: {"ignoreOnClassesPattern": ""}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "LateinitUsage",
    origin: Origin::Detekt,
    set: "potential-bugs",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &["**/test/**", "**/androidTest/**", "**/commonTest/**", "**/jvmTest/**", "**/androidUnitTest/**", "**/androidInstrumentedTest/**", "**/jsTest/**", "**/iosTest/**"],
    aliases: &[],
};

pub struct Rule {
    ignore_on_classes_pattern: Pattern,
}

enum Pattern {
    /// The default, "": it matches no class name.
    Empty,
    Regex(Regex),
    /// A pattern the prelude's `Regex` cannot compile: the rule reports nothing rather than guess.
    Unsupported,
}

impl Default for Rule {
    fn default() -> Rule {
        let mut r = Rule { ignore_on_classes_pattern: Pattern::Empty };
        r.configure(&RuleConfig::empty());
        r
    }
}

/// Where a property that is not a member or top-level one starts. The Kotlin parser binds only a
/// doc comment to a local variable, not the plain comments above it ("they are likely commenting
/// a few statements below", `KotlinExpressionParsing.parseLocalDeclaration`); `psi_start` binds
/// both, as is right for members.
fn local_start(f: &KtFile, prop: u32) -> u32 {
    let first = f.span(prop).0;
    let t = f.tree.tok_start[prop as usize];
    let prev_end = if t == 0 { 0 } else { f.tok(t - 1).end };
    let comments = &f.lexed.comments;
    let hi = comments.partition_point(|c| c.start < first);
    let lo = comments[..hi].partition_point(|c| c.start < prev_end);
    comments[lo..hi].iter().rev().find(|c| c.kind == CommentKind::KDoc).map_or(first, |c| c.start)
}

/// Whether the Kotlin parser reads a `lateinit` property where lintel's tree has one that is not
/// a statement of a block. There (the body of an `if`, `else` or loop, the subject of a `when`,
/// any other place for an expression) Kotlin parses an expression, and a declaration only if it
/// starts with an annotation: `if (c) lateinit var x: T` is the name `lateinit` followed by a
/// property without the modifier. As a body, the annotations must also be on the declaration's
/// line (`parseBlockLevelExpression`), or they annotate the expression `lateinit` instead.
/// Such code does not compile, but detekt reports on it.
fn is_declaration_in_expression_position(f: &KtFile, prop: u32, parent: K) -> bool {
    let tree = f.tree;
    let first = tree.tok_start[prop as usize];
    if f.tok(first).kind != T::At {
        return false;
    }
    if !matches!(parent, K::Then | K::Else | K::Body) {
        return true;
    }
    // The token after the leading run of annotations.
    let Some(list) = tree.child(prop, K::ModifierList) else { return false };
    let mut t = first;
    for a in tree.children(list) {
        if tree.tok_start[a as usize] != t {
            break;
        }
        t = tree.tok_end[a as usize];
    }
    !f.tok(t).nl_before()
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        let pattern = cfg.str("ignoreOnClassesPattern", "");
        self.ignore_on_classes_pattern = if pattern.is_empty() {
            Pattern::Empty
        } else {
            Regex::new(&pattern).map_or(Pattern::Unsupported, Pattern::Regex)
        };
    }

    fn kinds(&self) -> &'static [K] {
        &[K::Property]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        if !f.has_modifier(n, Soft::Lateinit) {
            return;
        }
        let tree = f.tree;
        let parent = tree.parent_of(n).map_or(K::File, |p| tree.k(p));
        let member = matches!(parent, K::File | K::ClassBody);
        if !member && parent != K::Block && !is_declaration_in_expression_position(f, n, parent) {
            return;
        }
        // detekt's `visitProperty` does not call super: a property declared inside another one
        // (in an object literal or a lambda of its initializer, in its delegate or its accessors)
        // is never visited.
        if tree.ancestor(n, &[K::Property]).is_some() {
            return;
        }
        match &self.ignore_on_classes_pattern {
            Pattern::Empty => {}
            Pattern::Unsupported => return,
            Pattern::Regex(re) => {
                // `containingClass()`: the nearest enclosing `KtClass` (a class, an interface or
                // an enum entry; objects are passed over), however far up.
                let class = tree.ancestor(n, &[K::Class, K::EnumEntry]);
                if class.and_then(|c| f.name(c)).map_or(false, |name| re.matches(std::str::from_utf8(name).unwrap_or(""))) {
                    return;
                }
            }
        }
        // `Entity.from(property)`: where the declaration starts, its comments included.
        let off = if member { psi_start(f, n) } else { local_start(f, n) };
        out.at(n, off, "Usages of lateinit should be avoided.");
    }
}
