package com.example.kts

import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule
import dev.detekt.api.RuleSet
import dev.detekt.api.RuleSetId
import dev.detekt.api.RuleSetProvider
import org.jetbrains.kotlin.psi.KtCallExpression
import org.jetbrains.kotlin.psi.KtFile

class ScriptRuleSetProvider : RuleSetProvider {
    override val ruleSetId = RuleSetId("Scripts")

    override fun instance(): RuleSet = RuleSet(ruleSetId, listOf(::NoPrintln, ::NoHardcodedVersion, ::ScriptKind))
}

/** `println(...)` anywhere, in a script or not. */
class NoPrintln(config: Config) : Rule(config, "Do not print.") {
    override fun visitCallExpression(expression: KtCallExpression) {
        super.visitCallExpression(expression)
        if (expression.calleeExpression?.text == "println") {
            report(Finding(Entity.from(expression), "println in ${if (expression.containingKtFile.isScript()) "a script" else "a file"}."))
        }
    }
}

/** A string argument that looks like a version, in a call named `implementation`. */
class NoHardcodedVersion(config: Config) : Rule(config, "Do not hardcode dependency versions.") {
    override fun visitCallExpression(expression: KtCallExpression) {
        super.visitCallExpression(expression)
        if (expression.calleeExpression?.text != "implementation") {
            return
        }
        val argument = expression.valueArguments.firstOrNull() ?: return
        val text = argument.getArgumentExpression()?.text ?: return
        if (text.count { it == ':' } == 2) {
            report(Finding(Entity.from(argument.asElement()), "Hardcoded version in $text."))
        }
    }
}

/** One finding per file naming whether it is a script, at the file. */
class ScriptKind(config: Config) : Rule(config, "Kind of file.") {
    override fun visitKtFile(file: KtFile) {
        super.visitKtFile(file)
        report(Finding(Entity.from(file), "${file.name} is a ${if (file.isScript()) "script" else "source file"}"))
    }
}
