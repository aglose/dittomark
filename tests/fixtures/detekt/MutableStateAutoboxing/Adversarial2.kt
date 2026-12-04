package p

val a = mutableStateOf(0x1F)
val b = mutableStateOf(0b101L)
val c = mutableStateOf(1_000uL)
val d = mutableStateOf(1e10)
val e = mutableStateOf(.5f)
val f = mutableStateOf(1.5F)
val g = mutableStateOf(-1)
val h = mutableStateOf((1))
val i = mutableStateOf(value = 2L)
val j = mutableStateOf<Int>(3)
val k = mutableStateOf('c')
val l = mutableStateOf(true)
val m = mutableStateOf(null)
val n = mutableStateOf(1, policy)
val o = kotlin.mutableStateOf(4)
val p = mutableStateOf(5).let { mutableStateOf(6) }
val q = "${mutableStateOf(7)}"
val r = mutableStateOf(1U)
val s = mutableStateOf(0XFFL)
val t = mutableStateOf(1.0e-3f)

@Ann(mutableStateOf(8))
fun annotated() {}

class Ctor(x: Int, y: List<Int>) {
    constructor(z: Float) : this(1, listOf()) {
        val s = mutableStateOf(z)
    }
    val first = mutableStateOf(x)
    init {
        val second = mutableStateOf(y)
    }
}

fun params(a: Int, a2: Long, b: Map<Int, Int>, c: Map<Int,Int>, d: ImmutableSet<Float>, e: PersistentMap<Long, Float>, f: kotlin.Int, g: Int?) {
    mutableStateOf(a)
    mutableStateOf(a2)
    mutableStateOf(b)
    mutableStateOf(c)
    mutableStateOf(d)
    mutableStateOf(e)
    mutableStateOf(f)
    mutableStateOf(g)
    mutableStateOf(`a`)
    mutableStateOf((a))
    mutableStateOf(a = a)
    fun nested(a: Double) {
        mutableStateOf(a)
        mutableStateOf(b)
    }
    val lam = { x: Long, (y, z): Pair<Int, Int> -> mutableStateOf(x) }
    val anon = fun(w: Float) = mutableStateOf(w)
    val obj = object {
        fun inner() = mutableStateOf(a)
    }
}

fun dup(a: Int, a: Long) {
    mutableStateOf(a)
}

fun defaults(a: Int, s: Any = mutableStateOf(a)) {}

fun `back ticked`(`p q`: Int) {
    mutableStateOf(`p q`)
}
