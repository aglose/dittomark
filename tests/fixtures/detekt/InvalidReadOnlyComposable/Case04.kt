object Content {
    val emitsContent: Unit
        @Composable
        get() {
        }
}

@ReadOnlyComposable
@Composable
fun Example() {
    Content.emitsContent
}
