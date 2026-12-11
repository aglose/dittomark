package c5

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable

val currentValue: Int
    @ReadOnlyComposable
    @Composable
    get() = 42

@ReadOnlyComposable
@Composable
fun Example(): Int = currentValue
