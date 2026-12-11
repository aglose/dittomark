package v

private class P(val a: Int, b: Int, private val c: Int) {
    fun inPrivate() = 1
    protected fun prot() = 2
    internal val iv = 3
    private var pv = 4
        get() = field
        set(value) { field = value }
    init {
        val inInit = 5
        fun funInInit() = inInit
    }
    constructor(x: String) : this(1, 2, 3)
    constructor(x: String, y: Int) : this(y, 2, 3) {
        val inCtor = x + y
    }
}

interface I {
    fun inIface()
    val ip: Int
}

abstract class Abs<T> {
    abstract fun a(p: T)
    companion object Named {
        public fun inCompanion() = 4
    }
}

fun <R> outer(param: Int, f: (Int) -> R): R {
    val local = 1
    var (d1, d2) = Pair(1, 2)
    fun localFun(lp: Int) = local + lp
    class Local(val lc: Int) {
        public fun inLocal() = 5
        val lp = 6
        private fun privLocal() = 7
    }
    val o = object : Runnable {
        override fun run() {}
        val objProp = 7
        public val pubObjProp = 8
        inner class InObj
    }
    object : Any() {}
    val lam = { x: Int -> x + local }
    for (i in 0..1) {
        val inLoop = i
    }
    return f(param)
}

val top = run {
    class InRun {
        fun inRunMember() = 1
    }
    8
}
val withLambda: (Int) -> Int = { y -> y }

object Obj {
    fun inObj() = 9
    val objVal by lazy { 10 }
}

enum class E(val v: Int) {
    A(1) {
        override fun toString() = "a"
    },
    B(2);
    fun eFun() = v
}

class Sup(val f: () -> Unit)
class Sub : Sup({
    class InSuperArg {
        fun m() = 1
    }
})

fun defaults(p: Int = run { class InDefault { fun d() = 1 }; 1 }) = p

typealias Alias = String
