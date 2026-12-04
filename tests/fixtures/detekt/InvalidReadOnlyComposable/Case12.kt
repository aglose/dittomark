@Composable
fun EmitsContent() {
}

@ReadOnlyComposable
@Composable
fun Example(): Unit = run label@{
    EmitsContent()
}
