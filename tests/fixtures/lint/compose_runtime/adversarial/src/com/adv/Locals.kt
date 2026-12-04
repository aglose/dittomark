package com.adv

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocal
import androidx.compose.runtime.ProvidableCompositionLocal
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.foundation.layout.RowScope

object Locals {
    val inObject = compositionLocalOf { 0 }
    @JvmField val jvmField = compositionLocalOf { 0 }
    private val privateOne = staticCompositionLocalOf { 0 }
    lateinit var lateOne: ProvidableCompositionLocal<Int>
    val withGetter: CompositionLocal<Int> get() = inObject
    val Int.extension: CompositionLocal<Int> get() = inObject
    val nullable: CompositionLocal<Int>? = null
    val `backtick` = compositionLocalOf { 1 }
    val LocalOk = compositionLocalOf { 1 }
    val localLower = compositionLocalOf { 1 }
    val LOCAL_UPPER = compositionLocalOf { 1 }
    val Localization = compositionLocalOf { 1 }
}

class WithCompanion {
    companion object {
        val inCompanion = compositionLocalOf { 0 }
    }
    val member = compositionLocalOf { 0 }
    val obj = object { val inLiteral = compositionLocalOf { 0 } }
    fun f() {
        val local = compositionLocalOf { 0 }
    }
}

enum class E {
    A {
        val inEntry = compositionLocalOf { 0 }
    };
    val inEnum = compositionLocalOf { 0 }
}

interface Ifc {
    val inInterface: CompositionLocal<Int>
    val inInterfaceDefault: CompositionLocal<Int> get() = Locals.inObject
}

abstract class Abs {
    abstract val abstractOne: CompositionLocal<Int>
    open val openOne: CompositionLocal<Int> = compositionLocalOf { 0 }
}

val parenthesized = (compositionLocalOf { 0 })
val qualified = androidx.compose.runtime.compositionLocalOf { 0 }
val generic = compositionLocalOf<String> { "" }
val labeled = compositionLocalOf l@{ 0 }

@Composable
fun Params1(a: Int, content: (@Composable () -> Unit)?) {}

@Composable
fun Params2(body: (@Composable () -> Unit)?, a: Int) {}

@Composable
fun Params3(vararg body: @Composable () -> Unit) {}

@Composable
fun Params4(body: @Composable RowScope.() -> Unit, a: Int) {}

@Composable
fun Params5(body: @Composable suspend () -> Unit) {}

@Composable
fun Params6(body: @Composable (() -> Unit), a: Int) {}

@Composable
fun Params7(body: (() -> Unit) = @Composable {}, a: Int) {}

@Composable
fun Params8(body: () -> Unit = (@Composable {}), a: Int) {}

@Composable
fun Params9(@Suppress("x") body: @Composable () -> Unit, a: Int) {}

@Composable
fun Params10(body: @Composable @Suppress("x") () -> Unit, a: Int) {}

@Composable
fun Params11(body: @Suppress("x") @Composable () -> Unit, a: Int) {}

@Composable
fun Params12(body: @Composable() () -> Unit, a: Int) {}

@Composable
fun Params13(body: @[Composable] () -> Unit, a: Int) {}

@Composable
fun Params14(body: @androidx.compose.runtime.Composable () -> Unit, a: Int) {}

@Composable
fun Params15(body: @Composable (x: Int) -> Unit, a: Int) {}

@Composable
fun Params16(body: @Composable (() -> Unit)? = null, a: Int) {}

@Composable
fun Params17(content: @Composable () -> Unit, a: Int) {}

@Composable
fun Params18(body: @Composable () -> Unit) {}

@Composable
fun Params19(a: Int, body: @Composable () -> Unit = {}) {}

class Ctor(body: @Composable () -> Unit, a: Int)

@Composable
fun Int.Params20(body: @Composable () -> Unit, a: Int) {}

@Composable
fun <T> Params21(body: @Composable () -> T, a: Int) {}
