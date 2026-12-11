package com.example.autocorrect

import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule
import org.jetbrains.kotlin.psi.KtCallExpression

/** `listOf()` with no elements: `emptyList()` says so. The fix changes the PSI in place. */
class EmptyListOf(config: Config) : Rule(config, "listOf() without elements.") {

    override fun visitCallExpression(expression: KtCallExpression) {
        super.visitCallExpression(expression)
        if (expression.calleeExpression?.text != "listOf") return
        if (expression.valueArguments.isNotEmpty()) return

        report(Finding(Entity.from(expression), "Use emptyList() for a list without elements."))

        if (autoCorrect) {
            // Stands in for a real fix (a `KtPsiFactory` replacement): any change to the PSI.
            expression.delete()
        }
    }
}
