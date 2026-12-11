package fx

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

class FxProvider : RuleSetProvider {
    override val ruleSetId: String = "fx"

    override fun instance(config: Config): RuleSet = RuleSet(ruleSetId, listOf(FxRule(config, 3), Plain(config)))
}

class FxRule(config: Config, private val limit: Int) : Rule(config) {
    override val issue = Issue(javaClass.simpleName, Severity.Style, "fixture", Debt.FIVE_MINS)

    override fun visitClass(klass: KtClass) {
        super.visitClass(klass)
        if (klass.declarations.size > limit) report(CodeSmell(issue, Entity.atName(klass), "too big"))
    }
}

class Plain(config: Config) : Rule(config) {
    override val issue = Issue("Plain", Severity.Style, "fixture", Debt.FIVE_MINS)
}
