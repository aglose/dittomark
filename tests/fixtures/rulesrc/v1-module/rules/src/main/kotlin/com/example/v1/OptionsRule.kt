package com.example.v1

import io.gitlab.arturbosch.detekt.api.CodeSmell
import io.gitlab.arturbosch.detekt.api.Config
import io.gitlab.arturbosch.detekt.api.Debt
import io.gitlab.arturbosch.detekt.api.Entity
import io.gitlab.arturbosch.detekt.api.Issue
import io.gitlab.arturbosch.detekt.api.Rule
import io.gitlab.arturbosch.detekt.api.Severity
import io.gitlab.arturbosch.detekt.api.config
import org.jetbrains.kotlin.psi.KtFile

/** Reports once per file with each option read as a rule of the 1.x API reads it. */
class OptionsRule(config: Config = Config.empty) : Rule(config) {
    override val issue = Issue("Options", Severity.CodeSmell, "Options.", Debt.FIVE_MINS)

    private val label: String by config("from-code")
    private val count: Int by config(3)
    private val enabled: Boolean by config(false)
    private val items: List<String> by config(listOf("i1"))
    private val raw: Int = valueOrDefault("rawCount", 9)

    override fun visitKtFile(file: KtFile) {
        super.visitKtFile(file)
        val shown = items.joinToString("|")
        report(CodeSmell(issue, Entity.from(file), "label=$label count=$count enabled=$enabled items=$shown raw=$raw"))
    }
}
