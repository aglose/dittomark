@Composable
fun EmitsContent() {
}

@ReadOnlyComposable
@Composable
fun Example(): () -> Unit = {
    EmitsContent()
}
