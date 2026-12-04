package com.example

import androidx.compose.runtime.Composable as C
import androidx.compose.runtime.CompositionLocal as CL
import androidx.compose.runtime.compositionLocalOf as clo
import kotlin.Unit as U
import kotlin.jvm.JvmStatic as Static
import kotlin.jvm.JvmName as Named

@C
fun aliasedLower() {}

@C
fun AliasedParams(body: @C () -> Unit, text: String) {}

// `U` is Unit; `Unit` itself is not imported any more.
@C
fun AliasedUnit(): U {}

@C
fun aliasedUnitLower(): U {}

@C
fun UnitHidden(): Unit = TODO()

@C
fun unitHidden(): Unit = TODO()

val aliasedBad = clo { 0 }
val aliasedTyped: CL<Int> = aliasedBad
val LocalAliased = clo { 0 }

val aliasedRenamed: U
    @C @Named("Renamed") get() = Unit

val notRenamed: U
    @C @JvmName("Renamed") get() = Unit

class AliasHost {
    companion object {
        @C
        @Static
        fun aliasStaticLower() {}

        // Not @JvmStatic here: that name is taken by the alias.
        @C
        @JvmStatic
        fun hiddenStaticLower() {}

        @C
        @kotlin.jvm.JvmStatic
        fun qualifiedStaticLower() {}
    }
}
