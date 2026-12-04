package extra

// A constructor carrying @Composable is a KtFunction the rule visits.
class Holder @Composable constructor(m: Modifier)

class Holder2 {
    @Composable
    constructor(a: Modifier, b: Modifier)
}

// Only a callee written exactly `Composable` makes a composable.
@androidx.compose.runtime.Composable
fun Qualified(m: Modifier) {}

@[Composable]
fun Grouped(m: Modifier) {}

@Composable
fun Cased(myMODIFIER: Modifier, other: Modifier, `modifier`: Modifier) {}

@Composable
fun Nullable(m: Modifier?, g: GlanceModifier) {}

@Composable
fun Single(`modifier`: Modifier) {}

@Composable
fun Lambda() {
    val l = { m: Modifier -> }
    @Composable
    fun Local(mod: Modifier) {}
}

fun NotComposable(m: Modifier) {}
