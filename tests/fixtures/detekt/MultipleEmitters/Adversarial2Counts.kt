package p

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

@Composable
fun LabeledReturn(modifier: Modifier = Modifier) {
    if (x) {
        Text("1")
        return@LabeledReturn
    }
    Text("2")
}

@Composable
fun PlainReturn(modifier: Modifier = Modifier) {
    if (x) {
        Text("1")
        return
    }
    Text("2")
}

@Composable
fun ReturnValue(modifier: Modifier = Modifier) {
    if (x) {
        Text("1")
        return Unit
    }
    Text("2")
}

@Composable
fun NestedReturn(modifier: Modifier = Modifier) {
    Text("0")
    if (x) {
        if (y) {
            Text("1")
            return
        }
    }
}

@Composable
fun LoopNoBraces(modifier: Modifier = Modifier) {
    for (i in 0..3) Text("$i")
}

@Composable
fun WhileNoBraces(modifier: Modifier = Modifier) {
    while (x) Text("a")
}

@Composable
fun DoWhile(modifier: Modifier = Modifier) {
    do { Text("a") } while (x)
}

@Composable
fun EmptyDo(modifier: Modifier = Modifier) {
    do while (x)
    Text("a")
}

@Composable
fun WithScope(modifier: Modifier = Modifier) {
    with(x) {
        Text("a")
        Text("b")
    }
}

@Composable
fun LabeledScope(modifier: Modifier = Modifier) {
    run lbl@{
        Text("a")
        Text("b")
    }
}

@Composable
fun AnnotatedScope(modifier: Modifier = Modifier) {
    run @Ann {
        Text("a")
        Text("b")
    }
}

@Composable
fun ParenScope(modifier: Modifier = Modifier) {
    run({
        Text("a")
        Text("b")
    })
}

@Composable
fun SafeLet(modifier: Modifier = Modifier) {
    x?.let {
        Text("a")
        Text("b")
    }
}

@Composable
fun DotLet(modifier: Modifier = Modifier) {
    x.let {
        Text("a")
        Text("b")
    }
}

@Composable
fun Elvis(modifier: Modifier = Modifier) {
    x?.let { Text(it) } ?: run {
        Text("a")
        Text("b")
    }
}

@Composable
fun ElvisChain(modifier: Modifier = Modifier) {
    a ?: b ?: run { Text("a"); Text("b") }
}

@Composable
fun WhenGuard(modifier: Modifier = Modifier) {
    when (x) {
        is Int if x > 3 -> { Text("a"); Text("b") }
        else -> Text("c")
    }
}

@Composable
fun WhenNoSubject(modifier: Modifier = Modifier) {
    when {
        a -> Text("a")
        b, c -> { Text("b"); Text("c") }
    }
}

@Composable
fun WhenEmpty(modifier: Modifier = Modifier) {
    when (x) {}
    Text("a")
}

@Composable
fun ElseIf(modifier: Modifier = Modifier) {
    if (a) Text("a") else if (b) { Text("b"); Text("c") } else Text("d")
}

@Composable
fun TryExpr(modifier: Modifier = Modifier) {
    try { Text("a"); Text("b") } catch (e: Exception) { }
}

@Composable
fun AnnotatedStatement(modifier: Modifier = Modifier) {
    @Suppress("x") Text("a")
    Text("b")
}

@Composable
fun ParenStatement(modifier: Modifier = Modifier) {
    (Text("a"))
    Text("b")
}

@Composable
fun LocalNonComposable(modifier: Modifier = Modifier) {
    fun helper() {
        Text("a")
        Text("b")
    }
}

@Composable
fun LocalComposable(modifier: Modifier = Modifier) {
    @Composable
    fun Helper() {
        Text("a")
        Text("b")
    }
    Text("c")
}

@Composable
fun LocalClassMember(modifier: Modifier = Modifier) {
    class L {
        fun h() { Text("a"); Text("b") }
    }
}

@Composable
fun ModifierArgEmitter(modifier: Modifier = Modifier) {
    Custom(modifier = Modifier)
    Other(Modifier.padding(1.dp))
}

@Composable
fun ModifierBacktick(modifier: Modifier = Modifier) {
    Custom(`modifier` = Modifier)
    Other((Modifier.padding(1.dp)))
}

@Composable
fun Dialogs(modifier: Modifier = Modifier) {
    AlertDialog(modifier = Modifier)
    Popup { Text("a"); Text("b") }
    Text("c")
}

@Composable
fun Expr(modifier: Modifier = Modifier) = Column { Text("a"); Text("b") }

@Composable
context(scope: ColumnScope)
fun Ctx() {
    Text("a")
    Text("b")
}

@Composable
fun ColumnScope.Recv() {
    Text("a")
    Text("b")
}

@Composable
fun `Back Ticked`() {
    Text("a")
}

@Composable
fun UsesBackTicked() {
    `Back Ticked`()
    Text("b")
}

@Composable
fun Cycle1() {
    Cycle2()
}

@Composable
fun Cycle2() {
    Cycle1()
    Text("x")
}

@Composable
fun Abstract()

@Composable
fun CallsAbstract() {
    Abstract()
    Text("x")
}
