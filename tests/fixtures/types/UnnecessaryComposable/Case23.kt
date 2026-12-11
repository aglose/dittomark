package c23

import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf

val LocalCount = compositionLocalOf { 0 }

@Composable
fun Example(items: List<Int>): List<Int> = items.map {
    it + LocalCount.current
}
