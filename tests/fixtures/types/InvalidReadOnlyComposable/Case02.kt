package c2

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable

@Composable
fun currentValue(): Int = 42

val value: Int
    @ReadOnlyComposable
    @Composable
    get() = currentValue()
