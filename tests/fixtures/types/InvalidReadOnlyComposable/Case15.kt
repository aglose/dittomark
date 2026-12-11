package c15

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ReadOnlyComposable

@Composable
fun EmitsContent() {
}

class DeferredRunner {
    fun run(block: () -> Unit) = block
}

@ReadOnlyComposable
@Composable
fun Example(runner: DeferredRunner): () -> Unit = runner.run {
    EmitsContent()
}
