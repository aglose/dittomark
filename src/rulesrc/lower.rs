//! Lowering: the Kotlin source of a rule module to `ir::Program`. **Frozen interface (E0);
//! owner: P-lower.** Frozen: `Lowered`, `lower`. The rest is P-lower's.
//!
//! Input is the module's `index::ModuleIndex` (greenlight's own parse, K tree, read once by
//! discovery), not the PSI view: rule modules are ordinary Kotlin, and the K tree with
//! `rules::psi` helpers is what every greenlight rule reads. Lowering builds the module's symbol
//! table (packages, imports with aliases, member imports from objects and companions, classes,
//! objects, top-level functions and properties, extensions), resolves names in Kotlin's order
//! (local, member incl. inherited and member extensions, explicit imports, same package, star
//! imports, default imports), and emits IR. It refuses (a `Body::Refused` naming the construct
//! and its position) rather than guess:
//!
//! - a construct outside the language subset (`try`, `typealias`, `operator fun`, `vararg`,
//!   `suspend`, an `object :` visitor passed to `accept`...): `admit::LANGUAGE` lists what is in;
//! - a name it cannot resolve to a project declaration, an `allow::Table` row or a PSI / host
//!   class (`unknown-member:Owner.name`, `unknown-class:Fq`);
//! - a call where Kotlin's static choice could differ from the evaluator's dynamic one
//!   (`static-dispatch`): same-name, same-arity project extensions on related receiver types; a
//!   project extension and a member (project or row) of the same name and arity on related types;
//!   a bare name in a lambda with receiver that both the receiver's possible classes and an outer
//!   scope declare.
//!
//! A file of the module with a syntax error lowers nothing: every declaration it has is absent,
//! and a rule that names one is refused (`syntax-error`).

#![allow(dead_code)]

use super::index::ModuleIndex;
use super::ir::{ClassId, Program};
use super::spec::ApiGen;
use std::sync::Arc;

/// The lowered module.
#[derive(Debug, Default)]
pub struct Lowered {
    pub program: Program,
    /// For each class of the index (`ModuleIndex::classes`, by index), its class in the program
    /// (`None` where lowering has none: a class of a file with syntax errors).
    pub class_ids: Vec<Option<ClassId>>,
}

impl Lowered {
    /// The program class of an index class.
    pub fn class_of(&self, index_class: u32) -> Option<ClassId> {
        self.class_ids.get(index_class as usize).copied().flatten()
    }
}

/// Lower a module. E0: an empty program that knows its files (nothing is admitted from it).
pub fn lower(gen: Option<ApiGen>, idx: &ModuleIndex) -> Lowered {
    let program = Program { gen, files: idx.files.iter().map(|f| Arc::from(f.rel.as_str())).collect(), ..Program::default() };
    Lowered { program, class_ids: vec![None; idx.classes.len()] }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_e0_lowering_keeps_the_files() {
        let mut problems = Vec::new();
        let idx = ModuleIndex::from_sources(vec![("m/R.kt".to_string(), b"class R".to_vec())], &mut problems);
        let l = lower(Some(ApiGen::V2), &idx);
        assert_eq!(l.program.files.len(), 1);
        assert!(l.program.classes.is_empty());
        assert_eq!(l.class_ids.len(), idx.classes.len());
        assert_eq!(l.class_of(0), None);
    }
}
