package gdiff

import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule
import dev.detekt.api.RuleSet
import dev.detekt.api.RuleSetId
import dev.detekt.api.RuleSetProvider
import org.jetbrains.kotlin.psi.KtExpression
import org.jetbrains.kotlin.psi.KtNamedFunction
import org.jetbrains.kotlin.psi.KtProperty
import org.jetbrains.kotlin.psi.KtStringTemplateExpression

class OverloadProvider : RuleSetProvider {
    override val ruleSetId = RuleSetId("Gdiff")

    override fun instance(): RuleSet = RuleSet(ruleSetId, listOf(::OwnReport, ::OverloadedHelpers))
}

// A private `report(KtExpression)` beside the inherited `report(Finding)`: same name, same arity,
// told apart by the argument's type alone (knit's HardcodedUiText).
class OwnReport(config: Config) : Rule(config, "A report overload of the rule's own.") {
    override fun visitStringTemplateExpression(expression: KtStringTemplateExpression) {
        super.visitStringTemplateExpression(expression)
        report(expression)
    }

    private fun report(expression: KtExpression) {
        report(Finding(Entity.from(expression), "literal ${expression.text}"))
    }
}

// Two project functions of one name and arity, chosen by the declared type of the argument.
class OverloadedHelpers(config: Config) : Rule(config, "Overloads chosen by the argument's type.") {
    override fun visitNamedFunction(function: KtNamedFunction) {
        super.visitNamedFunction(function)
        report(Finding(Entity.from(function), describe(function)))
    }

    override fun visitProperty(property: KtProperty) {
        super.visitProperty(property)
        report(Finding(Entity.from(property), describe(property)))
    }

    private fun describe(function: KtNamedFunction): String = "function ${function.name}"

    private fun describe(property: KtProperty): String = "property ${property.name}"
}
