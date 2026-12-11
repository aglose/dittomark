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
        val style = if (function.hasBlockBody()) Style.BLOCK else Style.EXPR
        val p = Pair(style.label, Limits.MAX)
        if (p.second > style.ordinal && Info(style.label, 1).copy(n = 2).n == 2) report(Finding(Entity.from(function), describe(style)))

    }
}

enum class Style(val label: String) {
    BLOCK("block"),
    EXPR("expression"),
}

object Limits {
    const val MAX = 3
}

data class Info(val label: String, val n: Int)

private fun describe(s: Style): String = when (s) {
    Style.BLOCK -> "a ${s.label} body"
    Style.EXPR -> "an ${s.label} body"
}
