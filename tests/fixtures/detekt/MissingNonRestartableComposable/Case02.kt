// does not report preview composables

annotation class Preview

@Preview
annotation class Variants

@Composable
fun Content() {}

@Preview
@Composable
fun DirectPreview() = Content()

@Variants
@Composable
fun CustomPreview() = Content()
