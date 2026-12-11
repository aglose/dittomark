package c12

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable

@Composable
fun EmitsContent() {
}

@ReadOnlyComposable
@Composable
fun Example(): Unit = run label@{
    EmitsContent()
}
