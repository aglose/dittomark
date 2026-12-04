// reports previews when ignoresPreviews is false

annotation class Preview

@Composable
fun Content() {}

@Preview
@Composable
fun PreviewContent() = Content()
