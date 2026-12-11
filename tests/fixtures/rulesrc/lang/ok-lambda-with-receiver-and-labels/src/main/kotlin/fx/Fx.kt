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
        val text = buildString {
            append("f:")
            function.valueParameters.forEachIndexed loop@{ i, p ->
                if (i > 2) return@loop
                append(p.name)
            }
        }
        val parts = function.valueParameters.map { it.name }.filterNotNull()
        val (first, second) = parts.take(2) + listOf("", "")
        outer@ for (a in parts) {
            for (b in parts) {
                if (a == b) continue@outer
            }
        }
        if (text.length > 10 && first != second) report(Finding(Entity.from(function), text))

    }
}
