@Composable
fun EmitsContent() {
}

@ReadOnlyComposable
@Composable
fun Example() {
    repeat(1) {
        EmitsContent()
    }
}
