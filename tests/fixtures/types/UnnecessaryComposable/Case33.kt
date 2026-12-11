package c33

import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf

val LocalCount = compositionLocalOf { 0 }

@Composable
fun Example(items: List<Int>) = items.forEachIndexed { index, item ->
    println(index + item + LocalCount.current)
}
