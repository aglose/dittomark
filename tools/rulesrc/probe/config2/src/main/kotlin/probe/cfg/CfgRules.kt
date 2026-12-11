package probe.cfg

import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule
import dev.detekt.api.RuleSet
import dev.detekt.api.RuleSetId
import dev.detekt.api.RuleSetProvider
import org.jetbrains.kotlin.psi.KtClass

/**
 * Configuration keys detekt reads for a plugin's rule (WP04): `severity` under the rule and
 * under its rule set, `aliases`, `ignoreAnnotated`, `excludes`, `@Suppress` by set, a rule set
 * with no `active` key, `--all-rules`. Every rule reports every class as `<ruleName>:<class>`.
 */
class CfgRuleSetProvider : RuleSetProvider {
    override val ruleSetId = RuleSetId("CfgSet")

    override fun instance(): RuleSet = RuleSet(
        ruleSetId,
        listOf(
            ::CfgSeverityFromSet,
            ::CfgSeverityOwn,
            ::CfgAliases,
            ::CfgIgnoreAnnotated,
            ::CfgExcludes,
            ::CfgClassReporter,
            ::CfgDefaultAlias,
            ::CfgNotConfigured,
        ),
    )
}

class CfgRuleSet2Provider : RuleSetProvider {
    override val ruleSetId = RuleSetId("CfgSet2")

    override fun instance(): RuleSet = RuleSet(ruleSetId, listOf(::CfgNoSetActive))
}

abstract class ClassReporter(config: Config) : Rule(config, "Reports every class") {
    override fun visitClass(klass: KtClass) {
        report(Finding(Entity.atName(klass), "${ruleName.value}:${klass.name}"))
        super.visitClass(klass)
    }
}

class CfgSeverityFromSet(config: Config) : ClassReporter(config)
class CfgSeverityOwn(config: Config) : ClassReporter(config)
class CfgAliases(config: Config) : ClassReporter(config)
class CfgIgnoreAnnotated(config: Config) : ClassReporter(config)
class CfgExcludes(config: Config) : ClassReporter(config)
class CfgClassReporter(config: Config) : ClassReporter(config)
class CfgNotConfigured(config: Config) : ClassReporter(config)
class CfgNoSetActive(config: Config) : ClassReporter(config)

/** 2.x has no `defaultRuleIdAliases`: the same rule as 1.x's, without it. */
class CfgDefaultAlias(config: Config) : ClassReporter(config)
