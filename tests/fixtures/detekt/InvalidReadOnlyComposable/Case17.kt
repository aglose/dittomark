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
