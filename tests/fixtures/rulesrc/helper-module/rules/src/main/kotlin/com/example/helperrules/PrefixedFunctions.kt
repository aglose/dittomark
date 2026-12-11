package com.example.helperrules

import com.example.shared.NamedDeclarationCheck
import dev.detekt.api.Config
import dev.detekt.api.Entity
import org.jetbrains.kotlin.psi.KtNamedFunction

/** A rule whose base class is a helper's: it calls the helper's members. */
class PrefixedFunctions(config: Config) : NamedDeclarationCheck(config, "Functions must not start with get or set.") {
    override fun visitNamedFunction(function: KtNamedFunction) {
        super.visitNamedFunction(function)
        val name = function.name ?: return
        if (startsWithAny(name, listOf("get", "set"))) {
            flag(Entity.atName(function), "Function $name starts with a property accessor prefix.")
        }
    }
}
