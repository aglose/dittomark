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
        val kind: Kind = if (function.hasBlockBody()) Kind.Block() else Kind.Expr("=")
        if (kind.describe().isNotEmpty()) report(Finding(Entity.from(function), kind.describe()))

    }
}

sealed class Kind {
    abstract fun describe(): String

    class Block : Kind() {
        override fun describe() = "block"
    }

    class Expr(private val sign: String) : Kind() {
        override fun describe() = "expression $sign"
    }
}
