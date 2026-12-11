package c17

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable

@Composable
fun EmitsContent() {
}

class DeferredItems {
    fun forEach(block: () -> Unit) = block
}

@ReadOnlyComposable
@Composable
fun Example(items: DeferredItems): () -> Unit = items.forEach {
    EmitsContent()
}
