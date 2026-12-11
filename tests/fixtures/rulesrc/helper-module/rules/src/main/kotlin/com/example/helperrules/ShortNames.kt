package com.example.helperrules

import com.example.shared.Names
import com.example.shared.isTooShort
import com.example.shared.text.describe
import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule
import org.jetbrains.kotlin.psi.KtNamedFunction
import org.jetbrains.kotlin.psi.KtParameter

/** A top-level helper function, a constant of a helper object and an extension from a helper package. */
class ShortNames(config: Config) : Rule(config, "Names must have at least ${Names.MIN_LENGTH} characters.") {
    override fun visitNamedFunction(function: KtNamedFunction) {
        super.visitNamedFunction(function)
        val name = function.name ?: return
        if (isTooShort(name)) {
            report(Finding(Entity.atName(function), "Function ${function.describe()} is too short (minimum ${Names.MIN_LENGTH})."))
        }
    }

    override fun visitParameter(parameter: KtParameter) {
        super.visitParameter(parameter)
        val name = parameter.name ?: return
        if (isTooShort(name) && !Names.ALLOWED.contains(name)) {
            report(Finding(Entity.atName(parameter), "Parameter $name is too short."))
        }
    }
}
