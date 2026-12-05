package p.d

class M { var n = 0; operator fun get(i: Int) = 0; operator fun set(i: Int, v: Int) {} }
class W(var m: M?, var list: MutableList<Int>)
annotation class A(val x: Int)
enum class E(val l: Any) { X(listOf<Void>()), Y(1) { override fun f() { val v: Void? = null } }; open fun f() {} }
open class Base(x: Any?)
class K : Base {
    constructor() : super(listOf<Void>())
    constructor(i: Int) : this(listOf<Void>(), 1)
    constructor(a: Any, i: Int) : super(a)
}
fun f(w: W, m: M) {
    m[listOf<Void>().size] += 1
    m[listOf<Void>().size]++
    w.m!!.n += listOf<Void>().size
    w.m?.n = listOf<Void>().size
    w.list += listOf<Void>().size
    ++m[listOf<Void>().size]
    val s = "${listOf<Void>()}"
    val r = 0..listOf<Void>().size
    val i = 1 in listOf<Int>() && listOf<Void>().isEmpty()
    val e = w.m?.let { listOf<Void>() } ?: emptyList<Void>()
    if (w.m == null as Void?) return
    for (x in listOf<Void>()) {}
    val (a, b) = listOf<Void>()
    while (listOf<Void>().isEmpty()) {}
    val l: Any = object { val x = listOf<Void>() }
    listOf<Void>()[0] += 1
    1.unknownOp<Void>() += 2
}
@Unknown(listOf<Void>())
fun g() {}
@A(x = emptyList<Void>().size)
class H
class I(val x: Any = listOf<Void>()) : Unknown(listOf<Void>())
class J : Unknown by listOf<Void>()
val unresolvedReceiver = nothing.here { listOf<Void>().also { v: Void -> } }
fun <T> contract() { val x: Any = emptyList<T>() as List<Void> }
val dup: Int = 1
val dup: Void? = null
fun dupf(): Void? = null
fun dupf(): Void? = null
val Int.ext: Void?
    get() {
        val q: Void? = null
        return q
    }
