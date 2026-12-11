package com.example.v1

import io.gitlab.arturbosch.detekt.api.CodeSmell
import io.gitlab.arturbosch.detekt.api.Config
import io.gitlab.arturbosch.detekt.api.Debt
import io.gitlab.arturbosch.detekt.api.Entity
import io.gitlab.arturbosch.detekt.api.Issue
import io.gitlab.arturbosch.detekt.api.Rule
import io.gitlab.arturbosch.detekt.api.Severity
import io.gitlab.arturbosch.detekt.api.config
import org.jetbrains.kotlin.psi.KtNamedFunction

/** Option lists in 1.x also come from a comma-separated string. */
class BannedWordsRule(config: Config = Config.empty) : Rule(config) {
    override val issue = Issue(javaClass.simpleName, Severity.Style, "Banned words in names.", Debt.FIVE_MINS)

    private val words: List<String> by config(listOf("foo"))

    override fun visitNamedFunction(function: KtNamedFunction) {
        super.visitNamedFunction(function)
        val name = function.name ?: return
        val hit = words.firstOrNull { name.contains(it, ignoreCase = true) } ?: return
        report(CodeSmell(issue, Entity.atName(function), "Function $name contains the banned word $hit."))
    }
}
