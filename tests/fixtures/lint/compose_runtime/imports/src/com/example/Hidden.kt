package com.example

import androidx.compose.runtime.*
import androidx.compose.runtime.Composable as C
import androidx.compose.runtime.CompositionLocal as CL
import androidx.compose.runtime.compositionLocalOf as clo

// A name imported under an alias is no longer imported by the `*`.
@Composable
fun hiddenLower() {}

@C
fun notHiddenLower() {}

@C
fun HiddenParams(body: @Composable () -> Unit, text: String) {}

@C
fun NotHiddenParams(body: @C () -> Unit, text: String) {}

val hiddenFactory = compositionLocalOf { 0 }
val notHiddenStatic = staticCompositionLocalOf { 0 }
val hiddenType: CompositionLocal<Int> = clo { 0 }
val aliasType: CL<Int> = clo { 0 }
val providableType: ProvidableCompositionLocal<Int> = clo { 0 }
