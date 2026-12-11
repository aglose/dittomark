package c26

import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf

val LocalCount = compositionLocalOf { 0 }

@Composable
fun AssociateExample(items: List<Int>): Map<Int, Int> = items.associate { item ->
    item to LocalCount.current
}

@Composable
fun AssociateByExample(items: List<Int>): Map<Int, Int> = items.associateBy { item ->
    item + LocalCount.current
}

@Composable
fun GroupByExample(items: List<Int>): Map<Int, List<Int>> = items.groupBy { item ->
    item + LocalCount.current
}
