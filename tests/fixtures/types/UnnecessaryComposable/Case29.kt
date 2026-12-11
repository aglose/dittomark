package c29

import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf

val LocalCount = compositionLocalOf { 0 }

@Composable
fun Example(items: Sequence<Int>): Sequence<Int> = items.map { item ->
    item + LocalCount.current
}
