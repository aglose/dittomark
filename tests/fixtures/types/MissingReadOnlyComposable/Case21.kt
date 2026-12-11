package c21

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable

@ReadOnlyComposable
@Composable
fun currentValue(): Int = 42

@Composable
fun Example(): Int = run {
    currentValue()
}
