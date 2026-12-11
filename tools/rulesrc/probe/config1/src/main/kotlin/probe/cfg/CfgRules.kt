package probe.cfg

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
 * Configuration keys detekt reads for a plugin's rule (WP04): `severity` under the rule and
 * under its rule set, `aliases`, `ignoreAnnotated`, `excludes`, `@Suppress` by set, a rule set
 * with no `active` key, `--all-rules`. Every rule reports every class as `<ruleId>:<class>`.
 */
class CfgRuleSetProvider : RuleSetProvider {
    override val ruleSetId: String = "CfgSet"

    override fun instance(config: Config): RuleSet = RuleSet(
        ruleSetId,
        listOf(
            CfgSeverityFromSet(config),
            CfgSeverityOwn(config),
            CfgAliases(config),
            CfgIgnoreAnnotated(config),
            CfgExcludes(config),
            CfgClassReporter(config),
            CfgDefaultAlias(config),
            CfgNotConfigured(config),
        ),
    )
}

class CfgRuleSet2Provider : RuleSetProvider {
    override val ruleSetId: String = "CfgSet2"

    override fun instance(config: Config): RuleSet = RuleSet(ruleSetId, listOf(CfgNoSetActive(config)))
}

abstract class ClassReporter(config: Config) : Rule(config) {
    override val issue = Issue(javaClass.simpleName, Severity.Style, "Reports every class", Debt.FIVE_MINS)

    override fun visitClass(klass: KtClass) {
        report(CodeSmell(issue, Entity.atName(klass), "$ruleId:${klass.name}"))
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

class CfgDefaultAlias(config: Config) : ClassReporter(config) {
    override val defaultRuleIdAliases: Set<String> = setOf("CfgDefaultAliasName")
}
