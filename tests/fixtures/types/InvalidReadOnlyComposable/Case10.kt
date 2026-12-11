package c10

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable

@Composable
fun EmitsContent() {
}

@ReadOnlyComposable
@Composable
fun Example(): () -> Unit = {
    EmitsContent()
}
