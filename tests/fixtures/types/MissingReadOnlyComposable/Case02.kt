package c2

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable

@ReadOnlyComposable
@Composable
fun currentValue(): Int = 42

val value: Int
    @Composable
    get() = currentValue()
