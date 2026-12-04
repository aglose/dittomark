package adv

@Composable
fun NullableLambda(modifier: Modifier = Modifier, onClick: (() -> Unit)?) {
    Text("a")
}

@Composable
fun SuspendLambda(modifier: Modifier = Modifier, onClick: suspend () -> Unit) {
    Text("a")
}

@Composable
fun ReceiverLambda(modifier: Modifier = Modifier, onClick: String.() -> Unit) {
    Text("a")
}

@Composable
fun AliasLambda(modifier: Modifier = Modifier, onClick: OnClick) {
    Text("a")
}

@Composable
fun FunInterfaceLambda(modifier: Modifier = Modifier, onClick: Action) {
    Text("a")
}

fun interface Action {
    fun run()
}

typealias OnClick = () -> Unit

@Composable
fun DoubleAnnotated(modifier: Modifier = Modifier, onClick: @Foo (@Composable () -> Unit)) {
    Text("a")
}

@Composable
fun NullableComposable(modifier: Modifier = Modifier, onClick: (@Composable () -> Unit)?) {
    Text("a")
}

@Composable
fun BacktickName(modifier: Modifier = Modifier, `onClick`: () -> Unit) {
    Text("a")
}

@Composable
fun UppercaseOn(modifier: Modifier = Modifier, On: () -> Unit) {
    Text("a")
}

@Composable
fun JustOn(modifier: Modifier = Modifier, on: () -> Unit) {
    Text("a")
}

@Composable
fun GlanceModifierParam(modifier: GlanceModifier = GlanceModifier, onClick: () -> Unit) {
    Text("a")
}

@Composable
fun NullableModifierParam(modifier: Modifier? = null, onClick: () -> Unit) {
    Text("a")
}

@Composable
fun EmitsInDefault(modifier: Modifier = Modifier, content: @Composable () -> Unit = { Text("a") }, onClick: () -> Unit) {
}

@Composable
fun EmitsInNestedFunction(modifier: Modifier = Modifier, onClick: () -> Unit) {
    fun nested() {
        Text("a")
    }
}

@Composable
fun EmitsInsideDialog(modifier: Modifier = Modifier, onClick: () -> Unit) {
    Dialog {
        Text("a")
    }
}

@Composable
fun EmitsInsideDialogArg(modifier: Modifier = Modifier, onClick: () -> Unit) {
    Dialog(Text("a")) {
    }
}

@Composable
fun EmitsByModifier(modifier: Modifier = Modifier, onClick: () -> Unit) {
    Custom(modifier = modifier)
}

@Composable
fun EmitsByModifierChain(modifier: Modifier = Modifier, onClick: () -> Unit) {
    Custom(Modifier.padding(1.dp))
}

@Composable
fun EmitsByLowerChain(modifier: Modifier = Modifier, onClick: () -> Unit) {
    Custom(modifier.padding(1.dp))
}

class Ctor @Composable constructor(modifier: Modifier = Modifier, onClick: () -> Unit) {
    @Composable
    constructor(modifier: Modifier, onTap: () -> Unit, x: Int) : this(modifier, onTap) {
        Text("a")
    }

    @Composable
    constructor(modifier: Modifier, onTap: () -> Unit) : this(modifier, onTap, 1) {
        Text("a")
    }
}

val anon = @Composable fun(modifier: Modifier, onClick: () -> Unit) {
    Text("a")
}

@Composable
fun KDocParam(
    modifier: Modifier = Modifier,
    /** The click. */
    onClick: () -> Unit,
) {
    Text("a")
}

@Composable
fun ComposableTrailing(modifier: Modifier = Modifier, onClick: @Composable () -> Unit) {
    Text("a")
}

@Composable
fun GroupedComposable(modifier: Modifier = Modifier, onClick: @[Composable] () -> Unit) {
    Text("a")
}
