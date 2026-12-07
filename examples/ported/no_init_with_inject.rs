//! A detekt rule ported to `dittomark::api::detekt`: "no `init` blocks in classes with an
//! `@Inject` constructor". Class and annotation queries, resolved.
//!
//! The original (Kotlin, detekt 1.23, a rule of the rule set `team-rules`):
//!
//! ```kotlin
//! class NoInitBlockWithInject(config: Config) : Rule(config) {
//!     override val issue = Issue(javaClass.simpleName, Severity.Maintainability,
//!         "Classes created by the DI graph should not do work in `init` blocks.", Debt.TEN_MINS)
//!
//!     private val injectAnnotations: List<String> by config(listOf("javax.inject.Inject", "jakarta.inject.Inject"))
//!
//!     override fun visitClassInitializer(initializer: KtClassInitializer) {
//!         super.visitClassInitializer(initializer)
//!         val klass = initializer.containingClassOrObject as? KtClass ?: return
//!         val constructors = listOfNotNull(klass.primaryConstructor) + klass.secondaryConstructors
//!         val injected = constructors.any { ctor ->
//!             ctor.annotationEntries.any { entry ->
//!                 val fq = bindingContext[BindingContext.ANNOTATION, entry]?.fqName?.asString()
//!                 fq in injectAnnotations
//!             }
//!         }
//!         if (injected) {
//!             report(CodeSmell(issue, Entity.from(initializer),
//!                 "`${klass.name}` has an `@Inject` constructor: move the work of its `init` block out of construction."))
//!         }
//!     }
//! }
//! ```

use dittomark::api::detekt::*;
use dittomark::config::RuleConfig;
use dittomark::rules::psi;

static INFO: RuleInfo = RuleInfo::new("team-rules", "NoInitBlockWithInject", "Classes created by the DI graph should not do work in `init` blocks.");

pub struct NoInitBlockWithInject {
    inject_annotations: Vec<String>,
}

const DEFAULT_ANNOTATIONS: &[&str] = &["javax.inject.Inject", "jakarta.inject.Inject"];

impl Default for NoInitBlockWithInject {
    fn default() -> Self {
        NoInitBlockWithInject { inject_annotations: DEFAULT_ANNOTATIONS.iter().map(|s| s.to_string()).collect() }
    }
}

impl Rule for NoInitBlockWithInject {
    fn info(&self) -> &'static RuleInfo {
        &INFO
    }

    fn configure(&mut self, cfg: &RuleConfig) {
        self.inject_annotations = cfg.list("injectAnnotations", DEFAULT_ANNOTATIONS);
    }

    fn visit_class_initializer(&self, cx: &mut RuleContext, initializer: u32) {
        let f = cx.file();
        // `containingClassOrObject as? KtClass`: an `init` block of an object is not asked about.
        let Some(class) = f.tree.ancestor(initializer, &[K::Class, K::ObjectDeclaration]) else { return };
        if f.tree.k(class) != K::Class {
            return;
        }
        let constructors: Vec<u32> = f.tree.child(class, K::PrimaryConstructor).into_iter().chain(psi::members(f, class).filter(|&m| f.tree.k(m) == K::SecondaryConstructor)).collect();
        // Report only what is known: an annotation the resolver cannot name says nothing.
        let injected = constructors.iter().any(|&ctor| self.inject_annotations.iter().any(|a| cx.has_annotation(ctor, a) == Some(true)));
        if injected {
            let name = f.name(class).map(|n| String::from_utf8_lossy(n).into_owned()).unwrap_or_default();
            cx.report(Finding::new(Entity::from(initializer), format!("`{name}` has an `@Inject` constructor: move the work of its `init` block out of construction.")));
        }
    }
}
