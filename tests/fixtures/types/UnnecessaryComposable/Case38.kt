package c38

import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf

val LocalCount = compositionLocalOf { 0 }

@Composable
fun FoldExample(items: List<Int>): Int = items.fold(0) { acc, item ->
    acc + item + LocalCount.current
}

@Composable
fun ReduceExample(items: List<Int>): Int = items.reduce { acc, item ->
    acc + item + LocalCount.current
}

@Composable
fun OnEachExample(items: List<Int>): List<Int> = items.onEach {
    LocalCount.current
}
