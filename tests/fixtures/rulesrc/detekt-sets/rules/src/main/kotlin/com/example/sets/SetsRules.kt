package com.example.sets

import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule
import dev.detekt.api.RuleSet
import dev.detekt.api.RuleSetId
import dev.detekt.api.RuleSetProvider
import dev.detekt.api.config
import org.jetbrains.kotlin.psi.KtCallExpression
import org.jetbrains.kotlin.psi.KtNamedFunction

class SetsRuleSetProvider : RuleSetProvider {
    override val ruleSetId = RuleSetId("Sets")

    override fun instance(): RuleSet = RuleSet(ruleSetId, listOf(::NoPrintln, ::LongFunction))
}

class NoPrintln(config: Config) : Rule(config, "Do not print.") {
    override fun visitCallExpression(expression: KtCallExpression) {
        super.visitCallExpression(expression)
        if (expression.calleeExpression?.text == "println") {
            report(Finding(Entity.from(expression), description))
        }
    }
}

/** A function with more than `limit` lines. */
class LongFunction(config: Config) : Rule(config, "Function is too long.") {
    private val limit: Int by config(10)

    override fun visitNamedFunction(function: KtNamedFunction) {
        super.visitNamedFunction(function)
        val lines = function.text.lines().size
        if (lines > limit) {
            report(Finding(Entity.atName(function), "${function.name} has $lines lines (limit $limit)."))
        }
    }
}
