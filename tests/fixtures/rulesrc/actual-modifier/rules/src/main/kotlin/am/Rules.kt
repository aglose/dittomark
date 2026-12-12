package am

import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule
import dev.detekt.api.RuleSet
import dev.detekt.api.RuleSetId
import dev.detekt.api.RuleSetProvider
import org.jetbrains.kotlin.lexer.KtTokens
import org.jetbrains.kotlin.psi.KtProperty

class AmProvider : RuleSetProvider {
    override val ruleSetId = RuleSetId("Am")

    override fun instance(): RuleSet = RuleSet(ruleSetId, listOf(::ModifierCheck))
}

class ModifierCheck(config: Config) : Rule(config, "Local convention") {
    override fun visitProperty(property: KtProperty) {
        if (!property.hasModifier(KtTokens.ACTUAL_KEYWORD)) {
            report(Finding(Entity.atName(property), "ordinary property"))
        }
    }
}
