package c1

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable

@Composable
fun EmitsContent() {
}

@ReadOnlyComposable
@Composable
fun Example(): Int {
    EmitsContent()
    return 42
}
