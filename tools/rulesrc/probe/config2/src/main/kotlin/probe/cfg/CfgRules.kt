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
 * with no `active` key, `--all-rules`, `autoCorrect` of a rule that is not `AutoCorrectable`.
 * Every rule reports every class as `<ruleName>:<class>`.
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
            ::CfgAutoCorrect,
            ::CfgAutoCorrectFromSet,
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

/**
 * `autoCorrect` as a rule reads it: `autoCorrect: true` under the rule and under its set, detekt
 * run without its autocorrect flag (as greenlight's oracle runs it), the rule not `AutoCorrectable`.
 */
open class CfgAutoCorrect(config: Config) : Rule(config, "Reports autoCorrect") {
    override fun visitClass(klass: KtClass) {
        report(Finding(Entity.atName(klass), "${ruleName.value}:${klass.name}:autoCorrect=$autoCorrect"))
        super.visitClass(klass)
    }
}

/** As `CfgAutoCorrect`, with `autoCorrect: true` under its set only. */
class CfgAutoCorrectFromSet(config: Config) : CfgAutoCorrect(config)
