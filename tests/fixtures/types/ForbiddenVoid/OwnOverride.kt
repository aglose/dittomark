package p.over

interface Foo<T>
annotation class Ann<T>
open class Base

class B : Base() {
    override fun a(x: Void, y: List<Void>): Void { TODO() }
    override fun Void.b() {}
    override fun <T : Void> c() {}
    override fun d(): List<Void>? = null
    override fun e(): (Void) -> Void = TODO()
    override fun f() {
        val a: Void? = null
        val b: (Void) -> Unit = {}
        val c = { x: Void -> }
        val d = fun(x: Void): Void = x
        fun local(x: Void): Void = x
        class L(x: Void, val y: Void) {
            val z: Void? = null
        }
        try {} catch (e: Void) {}
        for (i: Void in listOf<Void>()) {}
        listOf(1).map { (p: Void, q) -> }
        val o = object : Foo<Void> {
            val z: Void? = null
            override fun toString(x: Void): Void = x
        }
        val (m: Void, n) = Pair(1, 2)
    }
    override fun g(vararg x: Void) {}
    override fun h(x: @Ann<Void> Int) {}
    context(c: Void)
    override fun i() {}
    override val j: Void? get() = null
    override var k: Int = 0
        set(value: Void) {}
    override fun l(x: Int = (null as Void)) {}
    override fun m() = null as Void?
    fun n(x: Void): Void = x
    val o: (p: Void) -> Void = TODO()
    constructor(x: Void) : super()
    @Ann<Void> override fun q() {}
    override fun r(): @Ann<Void> Int = 1
    fun <T> s(x: List<Void>): Foo<List<Void>> = TODO()
}
fun Void.top(a: Array<out Void>, b: Foo<*>) {}

class Both : Base() {
    override fun a(x: List<Void>, y: Void): Map<String, Void> = TODO()
    override fun b() {
        val c: List<Void>? = null
        val d: Void? = null
    }
}
