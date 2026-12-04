@Composable
fun EmitsContent() {
}

@ReadOnlyComposable
@Composable
fun Example(): Int {
    EmitsContent()
    return 42
}
