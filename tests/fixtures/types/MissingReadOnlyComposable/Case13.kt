package c13

import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf

val LocalCount = compositionLocalOf { 0 }

val sideEffectingValue: Int
    get() = 1

@Composable
fun Example(): Int = LocalCount.current + sideEffectingValue
