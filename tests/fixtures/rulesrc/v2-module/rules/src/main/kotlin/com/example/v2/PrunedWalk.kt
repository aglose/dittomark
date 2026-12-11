package com.example.v2

import dev.detekt.api.Config
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule
import org.jetbrains.kotlin.psi.KtClass
import org.jetbrains.kotlin.psi.KtNamedFunction

/**
 * A class named `Hidden...` is not entered (no `super` call); any other class is reported before
 * and after its members; every function reached is reported with its enclosing class.
 */
class PrunedWalk(config: Config) : Rule(config, "Walk with pruning.") {
    private val stack = mutableListOf<String>()

    override fun visitClass(klass: KtClass) {
        val name = klass.name.orEmpty()
        if (name.startsWith("Hidden")) {
            return
        }
        stack.add(name)
        report(Finding(Entity.atName(klass), "enter $name depth ${stack.size}"))
        super.visitClass(klass)
        report(Finding(Entity.atName(klass), "leave $name"))
        stack.removeAt(stack.size - 1)
    }

    override fun visitNamedFunction(function: KtNamedFunction) {
        if (stack.isNotEmpty()) {
            report(Finding(Entity.atName(function), "fun ${function.name} in ${stack.last()}"))
        }
        super.visitNamedFunction(function)
    }
}
