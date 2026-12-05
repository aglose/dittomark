package own02

fun v(vararg xs: Int) {}
fun s(vararg xs: String) {}
fun l(vararg xs: Long) {}
fun sh(vararg xs: Short) {}
fun by(vararg xs: Byte) {}
fun ch(vararg xs: Char) {}
fun fl(vararg xs: Float) {}
fun db(vararg xs: Double) {}
fun bo(vararg xs: Boolean) {}
fun ui(vararg xs: UInt) {}
fun ul(vararg xs: ULong) {}
fun ub(vararg xs: UByte) {}
fun us(vararg xs: UShort) {}

typealias IA = IntArray

class Props(vararg val items: Int) {
    constructor(a: Int) : this(*intArrayOf(a))
    constructor(a: Int, b: Int) : this(*IA(2))
    val q = intArrayOf(1)
    fun f() = v(*this.q)
    fun g() = v(*q)
    fun h() = v(*this.items)

    companion object {
        val shared = intArrayOf(1)
        fun make(): IntArray = intArrayOf()
    }
}

fun kinds(a: IntArray, b: Array<String>, c: Boolean, arrs: Array<IntArray>, o: Any, vararg rest: Int) {
    v(*when { c -> a else -> rest })
    v(*try { a } catch (e: Exception) { rest })
    v(*arrs[0])
    v(*(o as IntArray))
    v(*o as IntArray)
    v(*(rest))
    v(*rest.also { })
    v(*a.let { it })
    v(*{ a }())
    v(*a.clone())
    v(*Props.shared)
    v(*Props.make())
    v(*Props.Companion.shared)
    v(*IA(3))
    v(*IA(3) { it })
    v(*IntArray(3))
    v(*kotlin.IntArray(3))
    v(*a.sortedArray())
    v(*a.plus(1))
    v(*(a + 1))
    v(*(a + a))
    v(*intArrayOf(1) + a)
    s(*b.apply { })
    s(*b.clone())
    s(*b.sliceArray(0..1))
    s(*b.copyOfRange(0, 1))
}

fun arrayFunctions() {
    l(*longArrayOf(1))
    sh(*shortArrayOf(1))
    by(*byteArrayOf(1))
    ch(*charArrayOf('a'))
    fl(*floatArrayOf(1f))
    db(*doubleArrayOf(1.0))
    bo(*booleanArrayOf(true))
    ui(*uintArrayOf(1u))
    ul(*ulongArrayOf(1u))
    ub(*ubyteArrayOf(1u))
    us(*ushortArrayOf(1u))
    s(*emptyArray())
    s(*emptyArray<String>())
    s(*arrayOfNulls<String>(1))
    s(*Array(1) { "" })
    s(*Array<String>(1) { "" })
    s(*arrayOf("a", "b"))
    s(*kotlin.arrayOf("a"))
    v(*kotlin.intArrayOf(1))
    v(*intArrayOf())
    v(*(intArrayOf()))
    v(*IntArray(0), *intArrayOf(2))
}

fun varargs(vararg strs: String, vararg2: Int = 0) {
    s(*strs)
    s(*strs, "x")
    s("x", *strs)
    s(*strs.copyOf())
    s(strs = *strs)
    val inner = { s(*strs) }
    fun local() = s(*strs)
    object {
        fun m() = s(*strs)
    }
}

fun varargLambdaParams(vararg strs: String) {
    run { s(*strs) }
    listOf(1).forEach { s(*strs) }
    val f: (Array<String>) -> Unit = { strs -> s(*strs) }
}

class VarargCtor(vararg strs: String) {
    val a = s(*strs)
    val b: Unit
    init {
        b = s(*strs)
    }
    fun m() = s()
}

class VarargCtorProp(vararg val strs: String) {
    val a = s(*strs)
    init {
        s(*strs)
    }
    fun m() = s(*strs)
    fun n() = s(*this.strs)
}

class ParentV(vararg strs: String)
class ChildV(vararg strs: String) : ParentV(*strs)
class ChildW(vararg val strs: String) : ParentV(*strs)
class ChildX(a: Array<String>) : ParentV(*a)
