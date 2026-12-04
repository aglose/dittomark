package extra

fun constants() {
    val a = mutableStateOf(1F)
    val b = mutableStateOf(1u)
    val c = mutableStateOf(1uL)
    val d = mutableStateOf(0x1FL)
    val e = mutableStateOf(1_000)
    val f = mutableStateOf('c')
    val g = mutableStateOf(true)
    val h = mutableStateOf(null)
    val i = mutableStateOf(value = 2.5)
    val j = mutableStateOf(1, policy)
    val k = mutableStateOf(-1)
    val l = mutableStateOf((1))
    val m = mutableStateOf<Int>(1)
    val n = mutableStateOf { 1 }
    val o = remember { mutableStateOf(1e5) }
    val p = mutableStateOf(1.0f)
    val q = mutableStateOf(1U)
    val r = mutableStateOf(0b101)
}

class Holder(x: Int, y: Long = mutableStateOf(x)) {
    constructor(z: Float) : this(1) {
        val s = mutableStateOf(z)
    }
}

fun lambdas() {
    val l = { x: Int, (a, b): Pair<Int, Int> -> mutableStateOf(x) }
    val anon = fun(y: Double) = mutableStateOf(y)
}

fun nested(x: Int) {
    fun inner(x: Int) {
        mutableStateOf(x)
    }
    mutableStateOf(x)
}

fun collections(
    a: List<Int>,
    b: PersistentSet<Long>,
    c: ImmutableMap<Float, Float>,
    d: Map<Int, Long>,
    e: List<String>,
    f: ImmutableInt,
    g: Map<Int,Int>,
    x: Int,
    x: String,
) {
    mutableStateOf(a)
    mutableStateOf(b)
    mutableStateOf(c)
    mutableStateOf(d)
    mutableStateOf(e)
    mutableStateOf(f)
    mutableStateOf(g)
    mutableStateOf(x)
    mutableStateOf(a.size)
    mutableStateOf(`a`)
}

fun receiver(n: Int) = n.mutableStateOf(n)
