package a

typealias First = Second
typealias Second = () -> Unit
typealias ComposableSlot = @Composable () -> Unit

fun interface Action {
    fun run()
}

fun interface ComposableAction {
    @Composable
    fun Content()
}

@Composable
fun MultiLine(
    text: String = "",
    @StringRes
    title: Int,
    modifier: Modifier = Modifier,
) {}

@Composable
fun KDocParam(
    /** The text. */
    text: String = "",
    // A plain comment.
    title: Int,
) {}

@Composable
fun CustomModifier(text: String = "", myModifier: MyModifier = MyModifier, title: Int) {}

@Composable
fun GlanceOrder(other: String = "", m: GlanceModifier = GlanceModifier, modifier: Modifier = Modifier) {}

@Composable
fun ModifierNamePreferred(a: Modifier = Modifier, modifier: Modifier = Modifier) {}

@Composable
fun TrailingAlias(a: String = "", b: Int, onClick: First) {}

@Composable
fun TrailingAlias2(a: String = "", b: Int, onClick: Second) {}

@Composable
fun TrailingFunInterface(a: String = "", b: Int, action: Action) {}

@Composable
fun LenientNonComposable(onClick: () -> Unit = {}, a: Int) {}

@Composable
fun NotLenientComposable(content: @Composable () -> Unit = {}, a: Int) {}

@Composable
fun NotLenientAlias(content: ComposableSlot = {}, a: Int) {}

@Composable
fun LenientAlias(content: Second = {}, a: Int) {}

@Composable
fun LenientNullable(content: (() -> Unit)? = null, a: Int) {}

@Composable
fun NotLenientNullableComposable(content: (@Composable () -> Unit)? = null, a: Int) {}

@Composable
fun NotLenientConfig(content: Slot = {}, a: Int) {}

@Composable
fun NotLenientFunInterface(content: ComposableAction = ComposableAction {}, a: Int) {}

@Composable
fun LenientFunInterface(content: Action = Action {}, a: Int) {}

@Composable
fun NullableTrailing(a: String = "", b: Int, c: (() -> Unit)?) {}

@Composable
fun Vararg(a: String = "", vararg b: Int) {}

@Composable
fun Annotated(
    @Suppress("x") a: String = "",
    b: Int,
) {}

class C {
    @Composable
    fun Member(a: String = "", b: Int) {}
}

@Composable
fun Correct(a: Int, modifier: Modifier = Modifier, b: String = "", content: @Composable () -> Unit) {}

@Composable
fun NoParams() {}

@Composable
fun Lambda(
    a: String = "", b: Int,
    content: @Composable () -> Unit
) {}
