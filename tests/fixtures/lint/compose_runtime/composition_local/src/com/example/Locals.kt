package com.example

import androidx.compose.runtime.CompositionLocal
import androidx.compose.runtime.ProvidableCompositionLocal
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.compositionLocalWithComputedDefaultOf
import androidx.compose.runtime.staticCompositionLocalOf

// Made by one of the runtime's factories.
val LocalGood = compositionLocalOf { 0 }
val bad = compositionLocalOf { 0 }
val badStatic = staticCompositionLocalOf { 0 }
val badComputed = compositionLocalWithComputedDefaultOf { 0 }
val withTypeArgument = compositionLocalOf<Int> { 0 }
val withNamedArgument = compositionLocalOf(defaultFactory = { 0 })
val parenthesized = (compositionLocalOf { 0 })
val fullyQualified = androidx.compose.runtime.compositionLocalOf { 0 }
val fullyQualifiedStatic = androidx.compose.runtime.staticCompositionLocalOf { 0 }
var mutable = compositionLocalOf { 0 }
private val privateBad = compositionLocalOf { 0 }
internal val internalBad = compositionLocalOf { 0 }
@JvmField val jvmField = compositionLocalOf { 0 }
val `backtick bad` = compositionLocalOf { 0 }

// "Local", in any case, at the start.
val localLower = compositionLocalOf { 0 }
val LOCAL_UPPER = compositionLocalOf { 0 }
val LoCaL = compositionLocalOf { 0 }
val Locale = compositionLocalOf { 0 }
val `Local with spaces` = compositionLocalOf { 0 }
val Loca = compositionLocalOf { 0 }
val Loc = compositionLocalOf { 0 }
val myLocal = compositionLocalOf { 0 }
val _Local = compositionLocalOf { 0 }

// The type written out.
val typed: CompositionLocal<Int> = LocalGood
val typedProvidable: ProvidableCompositionLocal<Int> = LocalGood
val typedNullable: ProvidableCompositionLocal<Int>? = null
val typedQualified: androidx.compose.runtime.CompositionLocal<Int> = LocalGood
val typedQualifiedNullable: androidx.compose.runtime.ProvidableCompositionLocal<Int>? = null
val LocalTyped: CompositionLocal<Int> = LocalGood
lateinit var lateBad: ProvidableCompositionLocal<Int>
lateinit var LocalLate: ProvidableCompositionLocal<Int>

// The type written wins over the initializer.
val asAny: Any = compositionLocalOf { 0 }
val asAnyNullable: Any? = compositionLocalOf { 0 }

// Not a CompositionLocal.
val notALocal = 3
val listOfLocals = listOf(compositionLocalOf { 0 })
val listTyped: List<CompositionLocal<Int>> = emptyList()
val function: () -> CompositionLocal<Int> = { LocalGood }
val current = LocalGood.hashCode()
val pair = compositionLocalOf { 0 } to 1
val other = otherFactory { 0 }
val qualifiedOther = com.example.otherFactory { 0 }
val member = Factory.compositionLocalOf { 0 }

fun <T> otherFactory(f: () -> T): T = f()

object Factory {
    fun <T> compositionLocalOf(f: () -> T): T = f()
}

// No field: a getter, a delegate.
val getterOnly: CompositionLocal<Int> get() = LocalGood
val String.extension: CompositionLocal<Int> get() = LocalGood
val lazyOne by lazy { compositionLocalOf { 0 } }
val lazyTyped: CompositionLocal<Int> by lazy { compositionLocalOf { 0 } }

// A field, with accessors.
val withGetterAndInitializer: CompositionLocal<Int> = LocalGood
    get() = field
var varWithGetter: CompositionLocal<Int> = LocalGood
    get() = LocalGood
var varWithSetter = compositionLocalOf { 0 }
    set(value) {
        field = value
    }
var privateSet = compositionLocalOf { 0 }
    private set
