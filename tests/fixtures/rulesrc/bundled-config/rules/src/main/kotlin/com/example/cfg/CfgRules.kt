package com.example.cfg

import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule
import dev.detekt.api.RuleSet
import dev.detekt.api.RuleSetId
import dev.detekt.api.RuleSetProvider
import org.jetbrains.kotlin.psi.KtClass

/**
 * What the detekt configuration does to a plugin's rule: `severity` under the rule or its set,
 * `aliases`, `ignoreAnnotated`, `excludes`, `includes`, `active`, and `@Suppress` by id, set,
 * `set:id`, `all`. Every rule reports every class at its name as `<rule>:<class>`.
 */
class CfgRuleSetProvider : RuleSetProvider {
    override val ruleSetId = RuleSetId("Cfg")

    override fun instance(): RuleSet = RuleSet(
        ruleSetId,
        listOf(
            ::SeverityFromSet,
            ::SeverityOwn,
            ::Aliased,
            ::IgnoreAnnotated,
            ::ExcludesFile,
            ::IncludesOnly,
            ::Plain,
            ::TurnedOff,
            ::NotConfigured,
        ),
    )
}

/** A rule set that is turned off: its rules are off even where they say `active: true`. */
class CfgOffRuleSetProvider : RuleSetProvider {
    override val ruleSetId = RuleSetId("CfgOff")

    override fun instance(): RuleSet = RuleSet(ruleSetId, listOf(::InOffSet))
}

abstract class ClassReporter(config: Config) : Rule(config, "Reports every class") {
    override fun visitClass(klass: KtClass) {
        report(Finding(Entity.atName(klass), "${ruleName.value}:${klass.name}"))
        super.visitClass(klass)
    }
}

class SeverityFromSet(config: Config) : ClassReporter(config)
class SeverityOwn(config: Config) : ClassReporter(config)
class Aliased(config: Config) : ClassReporter(config)
class IgnoreAnnotated(config: Config) : ClassReporter(config)
class ExcludesFile(config: Config) : ClassReporter(config)
class IncludesOnly(config: Config) : ClassReporter(config)
class Plain(config: Config) : ClassReporter(config)
class TurnedOff(config: Config) : ClassReporter(config)
class NotConfigured(config: Config) : ClassReporter(config)
class InOffSet(config: Config) : ClassReporter(config)
