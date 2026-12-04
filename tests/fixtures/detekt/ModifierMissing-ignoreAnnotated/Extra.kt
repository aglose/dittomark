package extra

@Composable
fun PublicEmits() {
    Text("a")
}

@Composable
public fun ExplicitPublic() {
    Text("a")
}

@Composable
internal fun InternalEmits() {
    Text("a")
}

@Composable
private fun PrivateEmits() {
    Text("a")
}

open class Holder {
    @Composable
    protected fun ProtectedEmits() {
        Text("a")
    }

    @Composable
    fun MemberEmits() {
        Text("a")
    }
}

@Composable
fun Outer(modifier: Modifier = Modifier) {
    // A local function is never public.
    @Composable
    fun LocalEmits() {
        Text("a")
    }

    @Composable
    internal fun LocalInternal() {
        Text("a")
    }

    class LocalClass {
        @Composable
        fun InLocalClass() {
            Text("a")
        }
    }
    Box(modifier) { LocalEmits() }
}

val anonymous = object {
    @Composable
    fun InObjectLiteral() {
        Text("a")
    }
}

class WithInit {
    init {
        val o = object {
            @Composable
            fun InInit() {
                Text("a")
            }
        }
    }
}

@Composable
fun ReturnsUnit(): Unit {
    Text("a")
}

@Composable
fun ReturnsValue(): Int {
    Text("a")
    return 1
}

@Composable
fun ExpressionBody() = Text("a")

@Composable
fun ModifierChain() {
    Foo(Modifier.fillMaxWidth())
}

@Composable
fun NamedModifierArgument() {
    Foo(modifier = something)
}

@Composable
fun QuotedModifierArgument() {
    Foo(`modifier` = something)
}

@Composable
fun ParenthesizedChain() {
    Foo((Modifier.fillMaxWidth()))
}

@Composable
fun LowercaseChain() {
    Foo(modifier.fillMaxWidth())
}

@Composable
fun InsideDialog() {
    Dialog {
        Text("a")
    }
}

@Composable
fun InsideCustomDenylist() {
    PotatoDialog {
        Text("a")
    }
}

@Composable
fun DialogThenText() {
    Dialog { }
    Text("a")
}

@Composable
fun InDefault(content: @Composable () -> Unit = { Text("a") }) {}

@Composable
fun InLambda() {
    val l = @Composable { Text("a") }
}

@Composable
fun WithBanana(banana: BananaModifier) {
    Text("a")
}

@Composable
fun WithNullableModifier(modifier: Modifier?) {
    Text("a")
}

@Composable
fun Modifier.Receiver() {
    Text("a")
}

@Preview
@Composable
fun SomePreview() {
    Text("a")
}

@MyPreviewLight
@Composable
fun CustomPreview() {
    Text("a")
}

@Composable
fun `Quoted name`() {
    Text("a")
}

class Ctor @Composable constructor(x: Int = run { Text("a"); 1 })

/** KDoc above. */
@Composable
fun WithKdoc() {
    Text("a")
}

@Composable
@Suppress("x")
@Potato
fun IgnoredByRule() {
    Text("a")
}

@Composable
@Suppress
fun IgnoredByOption() {
    Text("a")
}

@Composable
@SuppressWarnings
fun NotIgnored() {
    Text("a")
}

@Composable
fun BananaParam(b: Banana) {
    Text("a")
}
