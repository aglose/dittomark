package c7

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocal
import androidx.compose.runtime.compositionLocalOf

fun localWithSideEffects(): CompositionLocal<Int> = compositionLocalOf { 0 }

@Composable
fun Example(): Int = localWithSideEffects().current
