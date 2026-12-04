package a

typealias Slot = @Composable () -> Unit

@Composable
fun NotTrailing(content: @Composable () -> Unit, text: String) {}

@Composable
fun Trailing(text: String, content: @Composable () -> Unit) {}

@Composable
fun NotComposableLambda(content: () -> Unit, text: String) {}

@Composable
fun AliasNotTrailing(content: Slot, text: String) {}

@Composable
fun NullableNotTrailing(content: (@Composable () -> Unit)?, text: String) {}

@Composable
fun NullableAnnotatedNotTrailing(content: @Composable (() -> Unit)?, text: String) {}

@Composable
fun ConfigNotTrailing(content: @Composable Plum, text: String) {}

@Composable
fun TwoContents(content: @Composable () -> Unit, content: @Composable () -> Unit, text: String) {}

@Composable
fun OtherName(body: @Composable () -> Unit, text: String) {}

@Composable
fun ReturnsValue(content: @Composable () -> Int, text: String) {}

fun NotComposable(content: @Composable () -> Unit, text: String) {}
