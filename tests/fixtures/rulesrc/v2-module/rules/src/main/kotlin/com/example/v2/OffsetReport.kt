package com.example.v2

import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule
import org.jetbrains.kotlin.psi.KtStringTemplateExpression

/** Reports the word `secret` inside a string at its own position: `Entity.from(element, offset)`. */
class OffsetReport(config: Config) : Rule(config, "Secret in a string literal.") {
    override fun visitStringTemplateExpression(expression: KtStringTemplateExpression) {
        super.visitStringTemplateExpression(expression)
        val text = expression.text
        val at = text.indexOf("secret")
        if (at >= 0) {
            report(Finding(Entity.from(expression, at), "secret at offset $at of ${text.length}."))
        }
    }
}
