package fx.shared

import org.jetbrains.kotlin.psi.KtNamedFunction

class NameAnalyzer {
    fun accepts(function: KtNamedFunction): Boolean = function.name == "x"
}

fun isShouty(name: String): Boolean = name.all { it.isUpperCase() }
