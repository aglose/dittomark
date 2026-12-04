package a

typealias Slot = @Composable () -> Unit
typealias NullableSlot = (@Composable () -> Unit)?
fun interface SlotInterface {
    @Composable
    fun Content()
}

@Composable
fun Twice(content: @Composable () -> Unit) {
    if (x) content() else content()
}

@Composable
fun Once(content: @Composable () -> Unit) {
    content()
}

@Composable
fun ReturnsInt(content: @Composable () -> Int) {
    content()
    content()
}

@Composable
fun Nullable(content: (@Composable () -> Unit)?) {
    content?.invoke()
    content?.invoke()
}

@Composable
fun NullableAnnotated(content: @Composable (() -> Unit)?) {
    content?.invoke()
    content?.invoke()
}

@Composable
fun NullableCalledDirectly(content: @Composable (() -> Unit)?) {
    content()
    content()
}

@Composable
fun AliasSlot(content: Slot) {
    content()
    content()
}

@Composable
fun InterfaceSlot(content: SlotInterface) {
    content()
    content()
}

@Composable
fun ConfigLambdaNotComposable(content: Plum) {
    content()
    content()
}

@Composable
fun ConfigLambdaComposable(content: @Composable Plum) {
    content()
    content()
}

@Composable
fun Shadowed(content: @Composable () -> Unit) {
    content()
    Column {
        val content = remember { movableContentOf { } }
        content()
    }
}

@Composable
fun ShadowedLater(content: @Composable () -> Unit) {
    content()
    content()
    val content = 1
}

@Composable
fun DestructuringShadow(content: @Composable () -> Unit) {
    content()
    val (content, other) = pair
    content()
}

@Composable
fun LambdaParameterDoesNotShadow(content: @Composable () -> Unit) {
    content()
    Column { content -> content() }
}

@Composable
fun SelfShadow(content: @Composable () -> Unit) {
    content()
    val content = content()
}

@Composable
fun InDefault(content: @Composable () -> Unit = { other() }, other: @Composable () -> Unit) {
    other()
}

@Composable
fun MultipleSlots(a: @Composable () -> Unit, b: @Composable () -> Unit) {
    a(); a(); b()
}

@Composable
fun Qualified(content: @Composable () -> Unit) {
    this.content()
    x.content()
}

@Composable
fun `Backticked`(`content`: @Composable () -> Unit) {
    `content`()
    content()
}
