//! detekt `ClassOrdering` (style).
//!
//! detekt source: detekt-rules-style/src/main/kotlin/dev/detekt/rules/style/ClassOrdering.kt
//! Default options: {}

use crate::rules::prelude::*;

pub const IMPLEMENTED: bool = true;

pub static META: RuleMeta = RuleMeta {
    id: "ClassOrdering",
    origin: Origin::Detekt,
    set: "style",
    default_active: false,
    severity: Severity::Error,
    default_excludes: &[],
    aliases: &[],
};

#[derive(Default)]
pub struct Rule;

/// detekt's `toSection`: where a member belongs in a class body. Members with no place in the
/// order (nested classes, non-companion objects, enum entries, type aliases) have none.
#[inline]
fn section(f: &KtFile, decl: u32) -> Option<u8> {
    match f.tree.k(decl) {
        K::Property | K::ClassInitializer => Some(0),
        K::SecondaryConstructor => Some(1),
        K::Fun => Some(2),
        K::ObjectDeclaration if is_companion(f, decl) => Some(3),
        _ => None,
    }
}

fn section_description(priority: u8) -> &'static str {
    match priority {
        0 => "property declarations and initializer blocks",
        1 => "secondary constructors",
        2 => "method declarations",
        _ => "companion object",
    }
}

/// detekt's `toDescription`, `null` for a missing name included.
fn description(f: &KtFile, decl: u32) -> String {
    let name = || f.name(decl).map_or("null".into(), String::from_utf8_lossy);
    match f.tree.k(decl) {
        K::Property => format!("property `{}`", name()),
        K::ClassInitializer => "initializer blocks".to_string(),
        K::SecondaryConstructor => "secondary constructor".to_string(),
        K::Fun => format!("method `{}()`", name()),
        _ => "companion object".to_string(),
    }
}

impl KtRule for Rule {
    fn meta(&self) -> &'static RuleMeta {
        &META
    }

    fn kinds(&self) -> &'static [K] {
        &[K::ClassBody]
    }

    fn node(&self, f: &KtFile, n: u32, out: &mut Sink) {
        let tree = f.tree;
        // A body already in order has nothing to report: that is nearly every body, and it is
        // decided without allocating.
        let mut highest = 0;
        let mut in_order = true;
        for decl in tree.children(n) {
            if let Some(s) = section(f, decl) {
                if s < highest {
                    in_order = false;
                    break;
                }
                highest = s;
            }
        }
        if in_order {
            return;
        }

        // detekt keeps a longest non-decreasing run of the members' sections and reports every
        // member outside it. Which longest run it keeps decides which members are reported, so
        // this is its dynamic programme with its tie-breaks: the first predecessor that gives
        // the longest run, and the first member at which the longest run ends.
        let members: Vec<(u32, u8)> = tree.children(n).filter_map(|d| section(f, d).map(|s| (d, s))).collect();
        let len = members.len();
        let mut dp = vec![1u32; len];
        let mut back: Vec<usize> = (0..len).collect();
        for i in 0..len {
            for j in 0..i {
                if members[i].1 >= members[j].1 && dp[i] < dp[j] + 1 {
                    dp[i] = dp[j] + 1;
                    back[i] = j;
                }
            }
        }
        let mut index = 0;
        for i in 1..len {
            if dp[i] > dp[index] {
                index = i;
            }
        }
        let mut kept = vec![false; len];
        loop {
            kept[index] = true;
            if back[index] == index {
                break;
            }
            index = back[index];
        }

        for i in 0..len {
            if kept[i] {
                continue;
            }
            let (decl, priority) = members[i];
            // Before the section of the first kept member above it that belongs later; failing
            // that, after the section of the last kept member anywhere that belongs earlier.
            let anchor = (0..i)
                .find(|&k| kept[k] && members[k].1 > priority)
                .map(|k| ("before", members[k].1))
                .or_else(|| (0..len).rev().find(|&k| kept[k] && members[k].1 < priority).map(|k| ("after", members[k].1)));
            let Some((direction, anchor)) = anchor else { continue };
            let msg = format!("{} should be declared {} {}.", description(f, decl), direction, section_description(anchor));
            // `Entity.from(declaration)`: at the comments bound to it, if any.
            out.at(decl, psi_start(f, decl), msg);
        }
    }
}
