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
