package adv

@Composable
fun InDefault(
    content: @Composable () -> Unit,
    other: @Composable () -> Unit = { content() },
) {
    content()
}

@Composable
fun ShadowedByLaterProperty(content: @Composable () -> Unit) {
    content()
    if (x) {
        content()
    }
    val content = {}
}

@Composable
fun ShadowedInInitializer(content: @Composable () -> Unit) {
    content()
    val content = remember { content() }
    content()
}

@Composable
fun ShadowedByDestructuring(content: @Composable () -> Unit) {
    val (content, other) = pair
    content()
    content()
}

@Composable
fun LambdaParamDoesNotShadow(content: @Composable () -> Unit) {
    items.forEach { content -> content() }
    items.forEach { (content, b) -> content() }
}

@Composable
fun LocalFunctionParamDoesNotShadow(content: @Composable () -> Unit) {
    fun local(content: () -> Unit) {
        content()
    }
    content()
}

@Composable
fun ShadowInOuterBlock(content: @Composable () -> Unit) {
    val content = 1
    run {
        content()
    }
    content()
}

@Composable
fun Qualified(content: @Composable () -> Unit) {
    this.content()
    x.content()
}

@Composable
fun Invoke(content: @Composable () -> Unit) {
    content.invoke()
    content.invoke()
}

@Composable
fun NullableInvoke(content: (@Composable () -> Unit)?) {
    content?.invoke()
    content?.invoke()
}

@Composable
fun NullableInvoke2(content: @Composable (() -> Unit)?) {
    content?.invoke()
    if (x) content?.invoke()
}

@Composable
fun NullableCalledDirectly(content: @Composable (() -> Unit)?) {
    content!!()
    content!!()
}

@Composable
fun NullableShadowed(content: @Composable (() -> Unit)?) {
    val content: (() -> Unit)? = null
    content?.invoke()
    content?.invoke()
}

@Composable
fun ReturnsInt(content: @Composable () -> Int) {
    content()
    content()
}

@Composable
fun QualifiedUnit(content: @Composable () -> kotlin.Unit) {
    content()
    content()
}

@Composable
fun DoubleAnnotation(content: @Foo (@Composable () -> Unit)) {
    content()
    content()
}

@Composable
fun SuspendComposable(content: suspend @Composable () -> Unit) {
    content()
    content()
}

@Composable
fun WithReceiver(content: @Composable RowScope.() -> Unit) {
    content()
    content()
}

@Composable
fun BackticksName(`content`: @Composable () -> Unit) {
    `content`()
    `content`()
}

@Composable
fun InStringTemplate(content: @Composable () -> Unit) {
    "${content()}"
    "${content()}"
}

@Composable
fun InNestedFunction(content: @Composable () -> Unit) {
    content()
    fun nested() {
        content()
    }
}

@Composable
fun InObjectLiteral(content: @Composable () -> Unit) {
    content()
    object {
        val content = 1
        fun x() = content()
    }
}

@Composable
fun ShadowAsSiblingOfIf(content: @Composable () -> Unit) {
    if (x) {
        val content = {}
    } else {
        content()
    }
    content()
}

@Composable
fun ShadowInWhenSubject(content: @Composable () -> Unit) {
    when (val content = 1) {
        else -> content()
    }
    content()
}

@Composable
fun ShadowInFor(content: @Composable () -> Unit) {
    for (content in items) {
        content()
    }
    content()
}

@Composable
fun AliasPlum(content: Plum) {
    content()
    content()
}

@Composable
fun AnnotatedPlum(content: @Composable Plum) {
    content()
    content()
}

@Composable
fun NullablePotato(content: Potato?) {
    content?.invoke()
    content?.invoke()
}

class Holder @Composable constructor(content: @Composable () -> Unit = {}, other: @Composable () -> Unit = { content(); content() }) {
    @Composable
    constructor(slot: @Composable () -> Unit, x: Int) : this(slot) {
        slot()
        slot()
    }
}

val anon = @Composable fun(content: @Composable () -> Unit) {
    content()
    content()
}

@Composable
fun ShadowedByAccessorProperty(content: @Composable () -> Unit) {
    val x: Int
        get() = content()
    content()
}

@Composable
fun DuplicateParams(content: @Composable () -> Unit, content: @Composable () -> Unit) {
    content()
    content()
}
