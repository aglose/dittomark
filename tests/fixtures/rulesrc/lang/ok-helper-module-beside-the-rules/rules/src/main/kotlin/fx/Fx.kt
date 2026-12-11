package fx

import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule
import dev.detekt.api.RuleSet
import dev.detekt.api.RuleSetId
import dev.detekt.api.RuleSetProvider
import fx.shared.NameAnalyzer
import fx.shared.isShouty
import org.jetbrains.kotlin.psi.*

class FxProvider : RuleSetProvider {
    override val ruleSetId = RuleSetId("fx")
    override fun instance() = RuleSet(ruleSetId, listOf(::FxRule, ::FxHelperRule))
}

// `NameAnalyzer` and `isShouty` are declared by the `shared` module beside this one, which
// provides no rule set: its sources are lowered with the rules'.
class FxRule(config: Config) : Rule(config, "fixture") {
    private val analyzer = NameAnalyzer()

    override fun visitNamedFunction(function: KtNamedFunction) {
        super.visitNamedFunction(function)
        if (analyzer.accepts(function)) report(Finding(Entity.from(function), "x"))
    }
}

class FxHelperRule(config: Config) : Rule(config, "fixture") {
    override fun visitNamedFunction(function: KtNamedFunction) {
        super.visitNamedFunction(function)
        if (isShouty(function.name ?: "")) report(Finding(Entity.from(function), "x"))
    }
}
