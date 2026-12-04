package p

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

class Ctor @Composable constructor(
    /** doc */
    m: Modifier,
    other: Modifier = Modifier,
) {
    @Composable
    constructor(
        // a comment
        mod: Modifier,
    ) : this(mod, mod)
}

val anon = @Composable fun(
    m: Modifier,
    `back tick`: Modifier,
    list: MutableList<Int>,
    st: MutableState<Int>?,
    multi: MutableList<
        Int>,
) {
    Box(m)
}

interface Iface {
    @Composable
    fun InInterface(m: Modifier)
}

abstract class Abs {
    @Composable
    abstract fun Abstract(m: Modifier)

    @Composable
    open fun Open(m: Modifier) {}

    @Composable
    protected fun Prot(m: Modifier) {}
}

@Composable
expect fun Expected(m: Modifier)

@Composable
actual fun Actual(m: Modifier) {}

@Composable
fun Modifier.Receiver(m: Modifier) {}

@Composable
fun GlanceModifier.GReceiver(m: Modifier) {}

@Composable
fun MODİFİER(MODİFİER: Modifier, ẞModifier: Modifier) {}

@Composable
fun Many(modifier: Modifier, contentModifier: Modifier, `ModIFIER`: Modifier, x: GlanceModifier = GlanceModifier) {}

@Composable
fun Vararg(vararg modifier: Modifier) {}

@Composable
fun Annotated(modifier: @Ann Modifier) {}

@Composable
fun Qualified(modifier: androidx.compose.ui.Modifier) {}

@Composable
fun Nullable(modifier: Modifier?) {}

@Composable
fun Parenthesized(modifier: (Modifier)) {}

@[Composable]
fun Grouped(m: Modifier) {}

@Composable()
fun Parens(m: Modifier) {}

@androidx.compose.runtime.Composable
fun FullyQualified(m: Modifier) {}

@get:Composable
fun UseSite(m: Modifier) {}

fun Lambdas() {
    val l = @Composable { m: Modifier -> Text("x") }
    val l2 = { @Composable fun(m: Modifier) {} }
}

@Composable
fun Params(
    a: HashMap<String, Int>,
    b: SparseBooleanArray?,
    c: SparseIntArray??,
    d: MutableIntState,
    e: MutableFloatFloatMap?,
    f: MutableState<*>,
    g: kotlin.collections.MutableList<Int>,
    h: MutableList<Int>? = null,
    i: () -> MutableList<Int>,
    j: ArrayList<Int>  ,
    k: MutableStateFlow<Int>,
    l: MutableStateList<Int>,
) {}
