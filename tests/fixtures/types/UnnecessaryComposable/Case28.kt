package c28

import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf

val LocalCount = compositionLocalOf { 0 }

@Composable
fun AssociateExample(items: Sequence<Int>): Map<Int, Int> = items.associate { item ->
    item to LocalCount.current
}

@Composable
fun AssociateByExample(items: Sequence<Int>): Map<Int, Int> = items.associateBy { item ->
    item + LocalCount.current
}

@Composable
fun GroupByExample(items: Sequence<Int>): Map<Int, List<Int>> = items.groupBy { item ->
    item + LocalCount.current
}

@Composable
fun FoldExample(items: Sequence<Int>): Int = items.fold(0) { acc, item ->
    acc + item + LocalCount.current
}
