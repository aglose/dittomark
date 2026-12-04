package com.example

import androidx.compose.runtime.*

@Composable
fun starLower() {}

@Composable
fun StarParams(body: @Composable () -> Unit, text: String) {}

val starBad = compositionLocalOf { 0 }
val starTyped: ProvidableCompositionLocal<Int> = starBad
val starStatic = staticCompositionLocalOf { 0 }
