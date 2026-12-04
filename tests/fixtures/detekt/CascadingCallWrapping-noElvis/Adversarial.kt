// Adversarial cases: chains in every position and under every wrapper.
@file:Suppress("unused")
@file:JvmName(
    "x"
        .plus("y").plus("z")
)

package adversarial

annotation class Ann(val v: String = "")

class N {
    val n: N get() = this
    val q: N? get() = this
    var v: Int = 0
    fun f(vararg x: Any?): N = this
    fun <T> g(vararg x: Any?): N = this
    fun h(block: () -> Unit = {}): N = this
    operator fun get(i: Int): N = this
    operator fun invoke(): N = this
    operator fun not(): N = this
    operator fun unaryMinus(): N = this
    operator fun unaryPlus(): N = this
    operator fun inc(): N = this
    operator fun dec(): N = this
    operator fun plus(o: N): N = this
    infix fun and(o: N): N = this
    val `back tick`: N get() = this
    fun `back tick fun`(): N = this
}

class Positions(val c: N) {
    val p1 = c
        .f().f()
    val p2 by c
        .f().h()
    val p3: N
        get() = c
            .n.n
    var p4: N = c
        set(value) {
            field = value
                .f().f()
        }

    init {
        c
            .f().f()
    }

    constructor() : this(N()
        .f().f())

    fun defaults(x: N = c
        .f().f(), y: N? = c
        .q ?: c) = x

    fun template() = "a ${c
        .f().n} b ${c
        .q ?: c}"

    companion object {
        val k = N()
            .f().f()
    }

    enum class E(val n: N) {
        A(N()
            .f().f()) {
            override fun m() = n
                .f().f()
        };

        open fun m(): N = n
    }

    val literal = object : Any() {
        override fun toString() = c
            .f().toString()
    }

    @Ann("x"
        .plus("y").plus("z"))
    fun annotated() = Unit

    class Delegating(c: N) : CharSequence by c
        .toString().trim()
}

fun selectors(c: N, d: N?) {
    c
        .n.`back tick`
    c
        .n.`back tick fun`()
    c
        .f().g<List<Int>>(1 < 2, "a&b")
    c
        .f().h { }
    c
        .f().h({ })
    c
        .f().h() { }
    c
        .f().n.v = 1
    c
        .f().n.v += 1
    c
        .f().n.v++
    c
        .n.v
    c
        .f().f(1, "two", '3', 4.0, null, true, c)
    c
        .f().f("${c
            .f().f()}")
    c
        .f()   .f()
    c
        .f().	f()
    c
        .f()?.f()
    d
        ?.f()?.f()?.f()
    d
        ?.f()!!.f()!!.f()
    d
        ?.q?.q
    d
        ?.q!!.q
    c
        .f().toString()::length
    c
        .f().n::f
    c
        .f().n::class
    c
        .f().n::class.java
    c
        .f()::class.java.name
    c
        .n::class.java
    (c
        .n)::class.java
}

fun receiverWrappers(c: N, d: N?, l: List<N>) {
    // Unary operators around a wrapped chain.
    c
        .f()!!.f()
    c
        .f()!!!!.f()
    (c
        .f())!!.f()
    c
        .n++.f()
    c
        .n--.f()
    c
        .f()!!
        .f()
    // Not unary.
    c
        .f()[0].f()
    c
        .f()().f()
    c
        .f()[0]!!.f()
    (c
        .f() as N).f()
    (c
        .f() + c).f()
    l
        .first().f() and c.f().f()
    lbl@ c
        .f().f()
    @Ann c
        .f().f()
    c
        .h { }.f()
    c
        .h { }().f()
    c
        .h {
        }.f()
    run { c
        .f() }.f().f()
    if (true) c
        .f().f() else c
        .f()
        .f()
    when (c
        .f().f()) {
        c
            .f().f() -> Unit
        else -> c
            .f().f()
    }
    for (i in l
        .toList().indices) { }
    while (c
        .f().v > 0) { }
    try { c
        .f().f() } finally { c
        .f().f() }
    return c
        .f().h { return@h }
        .let { it
            .f().f() }
}

fun elvisShapes(c: N, d: N?): N {
    val a1 = d
        ?.q ?: c
    val a2 = d
        ?.q!! ?: c
    val a3 = d
        ?.q!!!! ?: c
    val a4 = !c
        .f() ?: c
    val a5 = -c
        .f() ?: c
    val a6 = +c
        .f() ?: c
    val a7 = ++c
        .n ?: c
    val a8 = --c
        .n ?: c
    val a9 = c
        .n++ ?: c
    val a10 = !+c
        .f() ?: c
    val a11 = !-c
        .f() ?: c
    val a12 = !(c
        .f()) ?: c
    val a13 = lbl@ d
        ?.q ?: c
    val a14 = @Ann d
        ?.q ?: c
    val a15 = (d
        ?.q) ?: c
    val a16 = d
        ?.q ?: d ?: c
    val a17 = d
        ?.q ?: d
        ?.q ?: c
    val a18 = d ?: d
        ?.q ?: c
    val a19 = d
        ?.q as? N ?: c
    val a20 = d
        ?.q?.f() ?: c
    val a21 = d
        ?.q ?: c.f()
        .f().f()
    val a22 = d
        ?.q[0] ?: c
    val a23 = d
        ?.q /* c */ ?: /* c */ c
    val a24 = d
        ?.q /* c
        */ ?: c
    val a25 = d
        ?.q ?: /* c
        */ c
    val a26 = d
        ?.q ?: { c }
    val a27 = d
        ?.q ?: c.h {
            println()
        }
    val a28 = d
        ?.q ?: if (true) c else c
            .f().f()
    val a29 = d
        ?.q?:c
    val a30 = d
        ?.q ?: c + c
    val a31 = d
        ?.q ?: c and c
    val a32 = d
        ?.q ?: c == c
    val a33 = (d
        ?.q ?: c) to (d
        ?.q?.q)
    val a34 = d
        ?.f() ?: return c
    val a35 = d
        ?.f() ?: throw IllegalStateException("a < b & c > d \"quoted\" 'single'")
    listOf(d
        ?.f() ?: c, d
        ?.f()?.f())
    return d
        ?.f() ?: c
}

fun deepChains(c: N) {
    c
        .f().f().f().f()
    c.f()
        .f().f()
        .f().f()
    c
        .f()
        .f().f()
    c.f().f()
        .f()
        .f().f().f()
    c
        .f(c
            .f().f()).f(c
            .f()
            .f())
    c.f {
        c
            .f().f()
    }.f()
    c
        .f(
        ).f(
        ).f()
}

val topLevel = N()
    .f().f()
val topLevelLambda = { c: N -> c
    .f().f() }
fun expressionBody(c: N) = c
    .f().f()
fun N.ext() = this
    .f().f()
fun N?.ext2() = this
    ?.f() ?: N()
fun <T : Any> T?.generic(o: T) = this
    ?.toString() ?: o

@Suppress("CascadingCallWrapping")
class SuppressedClass(c: N) {
    val x = c
        .f().f()
}

class PartlySuppressed(c: N, d: N?) {
    @Suppress("CascadingCallWrapping")
    val x = c
        .f().f()
    val y = c
        .f().f()
    val z = c
        .f().h {
            @Suppress("CascadingCallWrapping")
            val w = c
                .f().f()
            val e = @Suppress("CascadingCallWrapping") (d
                ?.f() ?: c)
            val g = d
                ?.f() ?: @Suppress("CascadingCallWrapping") c
        }
    val u = c
        .f().f(@Suppress("CascadingCallWrapping") c
            .f().f())
}
