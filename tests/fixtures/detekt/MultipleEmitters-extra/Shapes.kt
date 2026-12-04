package extra

@Composable
fun LocalNonComposable() {
    fun helper() {
        Text("a")
        Text("b")
    }
}

@Composable
fun LocalComposable() {
    @Composable
    fun Inner() {
        Text("a")
        Text("b")
    }
    Text("c")
}

@Composable
fun Elvis() {
    x?.let { Text(it) } ?: Text("b")
    Text("c")
}

@Composable
fun DotLet() {
    x.let { Text(it) }
    Text("c")
}

@Composable
fun SafeLetTwo() {
    x?.let {
        Text(it)
        Text(it)
    }
}

@Composable
fun SafeRunNotScope() {
    x?.forEach { Text(it) }
    Text("c")
}

@Composable
fun Loops() {
    for (i in xs) Text(i)
}

@Composable
fun WhileLoop() {
    while (x) { Text("a") }
}

@Composable
fun DoWhileLoop() {
    do { } while (x)
    Text("a")
}

@Composable
fun Whens() {
    when (x) {
        1 -> Text("a")
        2 -> { Text("b"); Text("c") }
        else -> {}
    }
}

@Composable
fun EmptyWhen() {
    when (x) {}
    Text("a")
}

@Composable
fun LabeledReturn() {
    if (x) {
        Text("a")
        return@LabeledReturn
    }
    Text("b")
}

@Composable
fun ReturnAfterTwo() {
    Text("a")
    if (x) {
        Text("b")
        return
    }
    Text("c")
}

@Composable
fun AnonymousFunction() {
    fun() {
        Text("a")
        Text("b")
    }
}

@Composable
fun WithScope() {
    with(x) {
        Text("a")
        Text("b")
    }
}

@Composable
fun RunTwoLambdas() {
    run({ Text("a") }) { Text("b") }
    Text("c")
}

@Composable
fun Modifier.Receiver() {
    Text("a")
    Text("b")
}

context(scope: BoxScope)
@Composable
fun ContextParam() {
    Text("a")
    Text("b")
}

@Composable
fun ExpressionBodied() = run {
    Text("a")
    Text("b")
}

interface Iface {
    @Composable
    fun NoBody()
}

@Composable
fun ModifierArgs() {
    Foo(modifier = x)
    Bar(Modifier.padding(1.dp))
}

@Composable
fun Denied() {
    Apple()
    Text("a")
}

@Composable
fun `Quoted`() {
    Text("a")
}

@Composable
fun UsesQuoted() {
    `Quoted`()
    Quoted()
    Text("b")
}

val anon = object {
    @Composable
    fun InObject() {
        Text("a")
        Text("b")
    }
}
