package p

open class Base(x: Any)

class C @Composable constructor(val s: Any = mutableStateOf(1)) : Base(mutableStateOf(2)) {
    @Composable constructor(x: Int) : this(mutableStateOf(3))
    @Composable constructor(x: String) : super(movableContentOf { })
    init { mutableStateOf(4) }
}

enum class E(val x: Any) {
    A(mutableStateOf(5)) {
        @Composable fun F() = mutableStateOf(6)
    };
}

@Composable @Ann(mutableStateOf(7)) fun Annotated() {}

@Composable
fun F(x: Any = mutableStateOf(8)) {
    mutableStateOf<Int>(9)
    androidx.compose.runtime.mutableStateOf(10)
    `mutableStateOf`(11)
    `remember` { mutableStateOf(12) }
    remember { 1 }.let { mutableStateOf(13) }
    rememberSaveable(saver = s) { mutableStateOf(14) }
    remember(mutableStateOf(15))()
    foo(remember)(mutableStateOf(16))
    remember<Int> { mutableStateOf(17).value }
    x.remember { mutableStateOf(18) }
    retain { derivedStateOf { 1 } }
    retained { derivedStateOf { 2 } }
    "${mutableStateOf(19)}"
    val y: Int @Composable get() = mutableStateOf(20).value
    class Local { val z = mutableStateOf(21); @Composable fun G() { movableContentWithReceiverOf<Int> { } } }
    object : Any() { val w = mutableStateOf(22) }
    @Composable fun Nested() { mutableIntStateOf(23); remember { @Composable fun Deep() { mutableLongStateOf(24) } } }
    (mutableStateOf)(25)
    mutableStateOf
    { mutableStateOf(26) }()
    mutableFloatFloatMapOf(); mutableIntListOf(); mutableStateListOf(); mutableStateMapOf<Int, Int>()
    when (val q = mutableStateOf(27)) { else -> derivedStateOf { } }
    try { mutableStateOf(28) } finally { movableContentOf {} }
    Foo(content = movableContentOf { }, other = remember { movableContentOf { } })
    lambda@{ mutableStateOf(29) }
    @Ann mutableStateOf(30)
    super.mutableStateOf(31)
    a?.mutableStateOf(32)
    a::mutableStateOf
}

val anon = @Composable fun() { mutableStateOf(33) }
val notComposable: @Composable () -> Unit = { mutableStateOf(34) }
@Composable fun Expr() = remember { mutableStateOf(35) } ?: mutableStateOf(36)
