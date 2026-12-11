package c25

import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf

val LocalCount = compositionLocalOf { 0 }

@Composable
fun Example(items: Sequence<Int>): Map<Int, Int> = items.associateWith { item ->
    item + LocalCount.current
}
