package com.example.cfg

import io.gitlab.arturbosch.detekt.api.CodeSmell
import io.gitlab.arturbosch.detekt.api.Config
import io.gitlab.arturbosch.detekt.api.Debt
import io.gitlab.arturbosch.detekt.api.Entity
import io.gitlab.arturbosch.detekt.api.Issue
import io.gitlab.arturbosch.detekt.api.Rule
import io.gitlab.arturbosch.detekt.api.RuleSet
import io.gitlab.arturbosch.detekt.api.RuleSetProvider
import io.gitlab.arturbosch.detekt.api.Severity
import org.jetbrains.kotlin.psi.KtClass

/**
 * `bundled-config` on detekt 1.x's API: the module's own `config/config.yml` gives the rules their
 * `severity`, `ignoreAnnotated`, `excludes` and `includes`, under the project's file.
 */
class CfgRuleSetProvider : RuleSetProvider {
    override val ruleSetId: String = "Cfg"

    override fun instance(config: Config): RuleSet = RuleSet(
        ruleSetId,
        listOf(
            SeverityFromSet(config),
            SeverityOwn(config),
            Aliased(config),
            IgnoreAnnotated(config),
            ExcludesFile(config),
            IncludesOnly(config),
            Plain(config),
            TurnedOff(config),
            NotConfigured(config),
        ),
    )
}

/** A rule set that is turned off: its rules are off even where they say `active: true`. */
class CfgOffRuleSetProvider : RuleSetProvider {
    override val ruleSetId: String = "CfgOff"

    override fun instance(config: Config): RuleSet = RuleSet(ruleSetId, listOf(InOffSet(config)))
}

abstract class ClassReporter(config: Config, id: String) : Rule(config) {
    override val issue = Issue(id, Severity.Style, "Reports every class", Debt.FIVE_MINS)

    override fun visitClass(klass: KtClass) {
        report(CodeSmell(issue, Entity.atName(klass), "${issue.id}:${klass.name}"))
        super.visitClass(klass)
    }
}

class SeverityFromSet(config: Config) : ClassReporter(config, "SeverityFromSet")
class SeverityOwn(config: Config) : ClassReporter(config, "SeverityOwn")
class Aliased(config: Config) : ClassReporter(config, "Aliased") {
    // 1.23.8 fails on an `aliases` list in the configuration (it casts it to a `Set`).
    override val defaultRuleIdAliases: Set<String> = setOf("AliasName")
}
class IgnoreAnnotated(config: Config) : ClassReporter(config, "IgnoreAnnotated")
class ExcludesFile(config: Config) : ClassReporter(config, "ExcludesFile")
class IncludesOnly(config: Config) : ClassReporter(config, "IncludesOnly")
class Plain(config: Config) : ClassReporter(config, "Plain")
class TurnedOff(config: Config) : ClassReporter(config, "TurnedOff")
class NotConfigured(config: Config) : ClassReporter(config, "NotConfigured")
class InOffSet(config: Config) : ClassReporter(config, "InOffSet")
