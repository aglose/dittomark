package c16

import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf

val LocalCount = compositionLocalOf { 0 }

@Composable
fun Example(value: Int = LocalCount.current): Int = value
