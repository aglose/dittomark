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
    override fun instance() = RuleSet(ruleSetId, listOf(::FxRule))
}

class FxRule(config: Config) : Rule(config, "fixture") {
    override fun visitNamedFunction(function: KtNamedFunction) {
        super.visitNamedFunction(function)
        class Local(val n: Int)
        if (Local(1).n > 0) report(Finding(Entity.from(function), "x"))

    }
}
