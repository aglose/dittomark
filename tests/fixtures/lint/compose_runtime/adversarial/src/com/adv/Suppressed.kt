@file:Suppress("unused")
package com.adv

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember

@Suppress("ComposableNaming")
@Composable
fun suppressedLower() {}

@Composable
@Suppress("RememberReturnType")
fun Suppressed2() {
    remember { counter = 1 }
}

@Composable
fun Suppressed3() {
    @Suppress("RememberReturnType")
    val x = remember { counter = 1 }
    @Suppress("RememberReturnType")
    remember { counter = 2 }
}

class Outer {
    /** doc */
    @Composable
    fun lowerDoc() {}

    @Composable // trailing comment
    fun lowerComment() {}

    @Composable fun lowerInline() {}

    @Composable
    internal fun lowerInternal() {}

    @Composable
    protected fun lowerProtected() {}

    @Composable
    private fun lowerPrivate() {}

    @Composable
    inline fun lowerInline2() {}

    @Composable
    external fun lowerExternal()
}

@Composable fun Expr(): Unit = Unit
@Composable fun expr4(): kotlin.Unit = Unit
@Composable fun Expr5(): Unit? = null
