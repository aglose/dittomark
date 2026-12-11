package com.example.shared.text

import org.jetbrains.kotlin.psi.KtNamedFunction

fun KtNamedFunction.describe(): String {
    val count = valueParameters.size
    return "$name/$count"
}
