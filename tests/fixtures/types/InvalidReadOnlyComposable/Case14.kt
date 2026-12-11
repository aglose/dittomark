package c14

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable

@Composable
fun EmitsContent() {
}

@ReadOnlyComposable
@Composable
fun Example(items: List<Int>) {
    items.forEach {
        EmitsContent()
    }
}
