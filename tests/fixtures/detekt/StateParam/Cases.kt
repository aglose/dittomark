package fixtures.stateparam

import androidx.compose.runtime.Composable

// From the original's tests.
@Composable
fun Something(a: State<String>) {}

@Composable
fun Something(
    a: IntState,
    b: FloatState,
    c: DoubleState,
    d: LongState
) {}

@Composable
fun Something(a: String, b: (Int) -> Unit) {}

@Composable
fun Something(a: MutableState<String>) {}

// The whole type text against `(State<.*>|(Int|Float|Double|Long)State)\??`.
@Composable
fun Shapes(
    a: State<String>?,
    b: IntState?,
    c: State<List<Map<String, Int>>>,
    d: State<*>,
    e: androidx.compose.runtime.State<Int>,
    f: @Stable State<Int>,
    g: State<
        Int>,
    h: StateFlow<Int>,
    i: BooleanState,
    j: State,
    k: State<Int>??,
    l: (State<Int>),
    m: State<Int>.() -> Unit,
    n: () -> State<Int>,
    o: ShortState,
    p: State< Int >,
    `q`: State<Int>,
) {}

fun NotComposable(a: State<String>) {}

class Holder @Composable constructor(val a: State<Int>, b: IntState)

@Composable
@Suppress("StateParam")
fun Suppressed(a: State<String>) {}
