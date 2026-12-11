package c3

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable

val currentValue: Int
    @ReadOnlyComposable
    @Composable
    get() = 42

@Composable
fun Example(): Int = currentValue
