package c7

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable

@ReadOnlyComposable
@Composable
fun localContext(): String = "context"

@ReadOnlyComposable
@Composable
fun Example(): String = localContext()
