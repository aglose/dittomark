package c4

import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf

val LocalCount = compositionLocalOf { 0 }

val currentValue: Int
    @Composable
    get() = LocalCount.current

@Composable
fun Example(): Int = currentValue
