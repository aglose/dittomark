package com.example.autocorrect

import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import org.jetbrains.kotlin.psi.KtDotQualifiedExpression

/** `xs.toList().toSet()`: `toSet()` alone makes the set. The fix rewrites the text after the walk. */
class RedundantToList(config: Config) : AutoCorrectRule(config, "toList() before toSet() is redundant.") {

    override fun visitDotQualifiedExpression(expression: KtDotQualifiedExpression) {
        super.visitDotQualifiedExpression(expression)
        val selector = expression.selectorExpression ?: return
        if (selector.text != "toSet()") return
        val receiver = expression.receiverExpression as? KtDotQualifiedExpression ?: return
        if (receiver.selectorExpression?.text != "toList()") return

        report(Finding(Entity.from(expression), "Drop toList() before toSet() (autoCorrect=$autoCorrect)."))

        if (autoCorrect) {
            pending.add(expression.text to "${receiver.receiverExpression.text}.toSet()")
        }
    }
}
