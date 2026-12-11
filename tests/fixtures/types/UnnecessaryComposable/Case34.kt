package c34

import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf

val LocalCount = compositionLocalOf { 0 }

inline fun <T> immediate(block: () -> T): T = block()

@Composable
fun Example(): Int = immediate {
    LocalCount.current
}
