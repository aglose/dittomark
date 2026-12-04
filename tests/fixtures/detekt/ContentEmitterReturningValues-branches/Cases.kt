package a

@Composable
fun Direct(): Int {
    Text("a")
    return 1
}

@Composable
fun DirectUnit(): Unit {
    Text("a")
}

@Composable
fun InIf(show: Boolean): Int {
    if (show) Text("a")
    return 1
}

@Composable
fun InLoop(items: List<Int>): Int {
    for (i in items) {
        Text("a")
    }
    return 1
}

@Composable
fun Denylisted(): Int {
    Box(Modifier) {}
    return 1
}

@Composable
fun CustomEmitter(): Int {
    Potato()
    return 1
}

@Composable
fun NamedModifier(): Int {
    Custom(modifier = Modifier)
    return 1
}

@Composable
fun ModifierChain(): Int {
    Custom(Modifier.padding(1.dp))
    return 1
}

@Composable
fun LowercaseModifierChain(modifier: Modifier): Int {
    Custom(modifier.padding(1.dp))
    return 1
}

@Composable
fun CallsDirect(): Int {
    Direct()
    return 1
}

@Composable
fun CallsInIf(): Int {
    InIf(true)
    return 1
}

@Composable
fun CallsCallsDirect(): String {
    CallsDirect()
    return ""
}

@Composable
fun ScopeFunction(): Int {
    run {
        Text("a")
    }
    return 1
}

@Composable
fun SafeLet(text: String?): Int {
    text?.let { Text(it) }
    return 1
}

@Composable
fun DotLet(text: String): Int {
    text.let { Text(it) }
    return 1
}

@Composable
fun Elvis(text: String?): Int {
    text?.let { Text(it) } ?: Text("b")
    return 1
}

@Composable
fun When(x: Int): Int {
    when (x) {
        1 -> Text("a")
        else -> {}
    }
    return 1
}

@Composable
fun EarlyReturn(x: Boolean): Int {
    if (x) {
        Text("a")
        return 2
    }
    return 1
}

@Composable
fun LocalComposable(): Int {
    @Composable
    fun Inner() {
        Text("a")
    }
    return 1
}

@Composable
fun LocalNonComposable(): Int {
    fun inner() {
        Text("a")
    }
    return 1
}

@Composable
fun Receiver.WithReceiver(): Int {
    Text("a")
    return 1
}

@Composable
fun ExpressionBody(): Int = Text("a").let { 1 }

@Composable
fun Dup(): Int {
    Text("a")
    return 1
}

@Composable
fun CallsDup(): Int {
    Dup()
    return 1
}

class Holder {
    @Composable
    fun Dup() {
    }
}

@Composable
fun Lambda(): Int {
    val x = @Composable { Text("a") }
    Column { Text("b") }
    return 1
}
