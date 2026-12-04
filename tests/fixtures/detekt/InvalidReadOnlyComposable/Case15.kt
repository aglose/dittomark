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
