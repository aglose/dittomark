package adv

@Composable
fun BlockComment(
    /* block */ text: String = "",
    title: Int,
) {}

@Composable
fun TrailingComment(
    text: String = "", // trailing
    title: Int, // other
) {}

@Composable
fun KDocAndLine(
    /** doc */
    // line after doc
    text: String = "",
    title: Int,
) {}

@Composable
fun LineThenKDoc(
    // line
    /** doc */
    text: String = "",
    title: Int,
) {}

@Composable
fun TwoKDocs(
    /** one */
    /** two */
    text: String = "",
    title: Int,
) {}

@Composable
fun SameLineKDoc(/** doc */ text: String = "", title: Int) {}

@Composable
fun Vararg(vararg texts: String = arrayOf(), title: Int) {}

@Composable
fun MultiLineDefault(
    text: String = listOf(
        "a",
        "b",
    ).joinToString(),
    title: Int,
) {}

@Composable
fun TabIndented(
	text: String = "",
	title: Int,
) {}

@Composable
fun Unicode(texté: String = "é", title: Int) {}

@Composable
fun AnnotatedModifier(text: String = "", modifier: @Foo Modifier = Modifier, title: Int) {}

@Composable
fun NullableModifier(text: String = "", modifier: Modifier? = null, title: Int) {}

@Composable
fun QualifiedModifier(text: String = "", modifier: androidx.compose.ui.Modifier = Modifier, title: Int) {}

@Composable
fun BacktickedModifierName(a: Modifier = Modifier, `modifier`: Modifier = Modifier, title: Int) {}

@Composable
fun TrailingNullableLambda(a: String = "", b: Int, onClick: (() -> Unit)?) {}

@Composable
fun TrailingSuspendLambda(a: String = "", b: Int, onClick: suspend () -> Unit) {}

@Composable
fun TrailingQualifiedAlias(a: String = "", b: Int, onClick: adv.LambdaType) {}

@Composable
fun LenientNullableComposable(content: (@Composable () -> Unit)? = null, a: Int) {}

@Composable
fun NotLenientNullableComposable(content: @Composable (() -> Unit)? = null, a: Int) {}

@Composable
fun LenientDoubleAnnotation(content: @Foo (@Composable () -> Unit) = {}, a: Int) {}

@Composable
fun OnlyDefaults(b: Int = 1, modifier: Modifier = Modifier) {}

@Composable
fun AllDefaultsWithLambda(b: Int = 1, modifier: Modifier = Modifier, content: @Composable () -> Unit) {}

val anon = /** doc */ @Composable fun(a: Int = 1, b: Int) {}

fun host() {
    foo(
        // comment
        @Composable fun(a: Int = 1, b: Int) {}
    )
}

class Ctor @Composable constructor(a: Int = 1, b: Int) {
    /** doc */
    @Composable constructor(a: String = "", b: String, c: Int) : this(1, 2)
}

@Composable
fun String.Receiver(a: Int = 1, b: Int) {}

@Composable
fun <T> Generic(a: T? = null, b: T) {}

@Composable
fun WithContext(
    a: Int = 1,
    b: Int,
    modifier: Modifier = Modifier,
    content: @Composable () -> Unit = {},
) {}

