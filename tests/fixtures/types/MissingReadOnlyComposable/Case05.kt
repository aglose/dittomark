package c5

import androidx.compose.runtime.Composable

val currentValue: Pair<Int, Int>
    @Composable
    get() = 1 to 2

@Composable
fun Example(): Int = currentValue.first
