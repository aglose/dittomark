package test.pkg

import com.google.errorprone.annotations.CompileTimeConstant

fun ov(@CompileTimeConstant s: String) {}
fun ov(s: Any) {}
fun two2(a: String, @CompileTimeConstant b: String = "d", block: () -> Unit = {}) {}

fun shadowing(@CompileTimeConstant p: String, q: String) {
    listOf("a").forEach { p -> lg(p) }
    listOf("a").forEach { lg(p) }
    run {
        val it = "x"
        lg(it)
    }
    listOf(1).forEach { val it2 = it; lg("$it2") }
    ov(q)
    ov(q as Any)
    ov(1)
    two2(b = "x", a = q)
    two2(q)
    two2("a") { lg(q) }
    two2(b = q, a = "a")
    logMany(xs = arrayOf(q))
    logMany(*arrayOf("a"))
    lg("${q.length}")
    lg("${p}")
    lg("${p}${"x"}")
    lg(p + q.length)
    lg(-q.length + 0)
    val (d1, d2) = Pair(q, q)
    lg(d1)
    for ((k, v) in mapOf(q to q)) {
        lg(k)
    }
    for (e in listOf(q)) {
        lg(e)
    }
    try {
    } catch (ex: Exception) {
        lg(ex.message!!)
        lg(ex.toString())
    }
    object {
        fun g() {
            lg(q)
            lg(p)
        }
    }
    class Inner {
        fun h() = lg(q)
    }
    lg(q.let { "x" })
    lg(q?.let { "y" } ?: "z")
    lg(q!!)
    lg((q))
    lg(((p)))
}

open class Root(@CompileTimeConstant val r: String) {
    constructor(@CompileTimeConstant r: String, n: Int) : this(r)
    constructor(x: Int) : this(x.toString())
}

class Sub(s: String) : Root(s) {
    constructor(s: String, n: Int) : this(s)
}

enum class WithCtor(@CompileTimeConstant val label: String) {
    A("a"), B("b")
}

abstract class Abs(@CompileTimeConstant private val inner: String)

class Outer {
    inner class In(@CompileTimeConstant val i: String)
}

class Vararg(@CompileTimeConstant vararg val xs: String)

class Defaults(@CompileTimeConstant val dflt: String = "d")

class KDocs {
    /** KDoc */
    @CompileTimeConstant val documented = "d"

    // line comment
    @CompileTimeConstant val lined = "l"

    @[CompileTimeConstant] val bracket = "b"

    @[CompileTimeConstant JvmField] val bracketJvm = "bj"

    @field:JvmField @CompileTimeConstant val fieldJvm = "fj"

    @CompileTimeConstant open val openVal = "o"

    @CompileTimeConstant private lateinit var lateVar: String

    @CompileTimeConstant lateinit var latePublic: String

    @CompileTimeConstant var withSetter = "s"
        private set

    @CompileTimeConstant val explicitGet = "e"
        get

    @CompileTimeConstant internal var internalVar = "iv"
}

@Suppress("CompileTimeConstant")
class SuppressedClass(@CompileTimeConstant val sc: String) {
    @CompileTimeConstant val inside = "i"
    fun f(q: String) = lg(q)
}

class Props {
    @CompileTimeConstant val p1 = "p"; @CompileTimeConstant val p2 = "q"
}

fun localVars(q: String) {
    var v = "x"
    lg(v)
    lateinit var lv: String
    lg(lv)
    var w = q
    w = "y"
    lg(w)
    val ok = "k"
    lg(ok)
}
