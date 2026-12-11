package c9

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable

fun currentValue(): Int = 42

@ReadOnlyComposable
@Composable
fun Example(): Int = currentValue()
