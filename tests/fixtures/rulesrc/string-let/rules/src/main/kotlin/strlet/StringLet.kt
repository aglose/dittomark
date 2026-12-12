package strlet

import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule
import dev.detekt.api.RuleSet
import dev.detekt.api.RuleSetId
import dev.detekt.api.RuleSetProvider
import org.jetbrains.kotlin.psi.KtNamedFunction

class StringLetProvider : RuleSetProvider {
    override val ruleSetId = RuleSetId("StrLet")

    override fun instance(): RuleSet = RuleSet(ruleSetId, listOf(::LetOrEmpty))
}

// A safe `let` whose body is a string template or literal is a `String?`: `orEmpty()` makes its
// null the empty string. `setCharAt` changes one UTF-16 unit of a builder in place.
class LetOrEmpty(config: Config) : Rule(config, "Safe lets of strings, and a builder changed in place.") {
    override fun visitNamedFunction(function: KtNamedFunction) {
        super.visitNamedFunction(function)
        val tag = function.name?.takeIf { it.startsWith("r") }?.let { " [$it]" }.orEmpty()
        val lit = function.name?.takeIf { it.length > 4 }?.let { "long" }.orEmpty()
        val sb = StringBuilder(function.name.orEmpty() + "!")
        sb.setCharAt(0, '_')
        report(Finding(Entity.from(function), "fun$tag lit=$lit sb=$sb"))
    }
}
