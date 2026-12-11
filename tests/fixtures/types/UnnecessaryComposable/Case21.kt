package c21

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable

@ReadOnlyComposable
@Composable
fun Example(): Int = 42

val value: Int
    @ReadOnlyComposable
    @Composable
    get() = 42
