package c16

import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf

val LocalCount = compositionLocalOf { 0 }

var count = 0

@Composable
fun Example(): Int {
    count += 1
    return LocalCount.current
}
