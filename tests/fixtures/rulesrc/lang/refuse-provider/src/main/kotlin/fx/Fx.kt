package fx

import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule
import dev.detekt.api.RuleSet
import dev.detekt.api.RuleSetId
import dev.detekt.api.RuleSetProvider
import org.jetbrains.kotlin.psi.*

class FxProvider : RuleSetProvider {
    override val ruleSetId = RuleSetId("fx")
    private val limit = 3

    override fun instance() = RuleSet(ruleSetId, listOf({ c: Config -> FxRule(c, limit) }))
}

class FxRule(config: Config, private val limit: Int) : Rule(config, "fixture") {
    override fun visitNamedFunction(function: KtNamedFunction) {
        super.visitNamedFunction(function)
        if (function.valueParameters.size > limit) report(Finding(Entity.from(function), "x"))
    }
}
