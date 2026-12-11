package c4

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable

val currentValue: Pair<Int, Int>
    @ReadOnlyComposable
    @Composable
    get() = 1 to 2

@Composable
fun Example(): Int = currentValue.first
