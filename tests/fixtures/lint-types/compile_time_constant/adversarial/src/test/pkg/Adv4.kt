package test.pkg

import com.google.errorprone.annotations.CompileTimeConstant

fun lgAny(@CompileTimeConstant a: Any?) {}
fun lgB(@CompileTimeConstant b: Boolean) {}
fun withBlock(@CompileTimeConstant b: () -> Unit) {}

typealias LoggerAlias = Logger

private object PrivObj {
    val inPriv = "x"
}

interface WithDefault {
    val dflt: String get() = "a"
}

class Accessors {
    @CompileTimeConstant var annotatedVar = "a"
        set(value) {
            lg(value)
            field = value
        }
    var plainVar = "b"
        set(value) {
            lg(value)
            field = value
        }
    val computed: String
        get() {
            lg(plainVar)
            return "c"
        }
    val typeAnn: @CompileTimeConstant String = "t"
    private @CompileTimeConstant var modFirst = "m"
}

class CtorMods(
    private @CompileTimeConstant var pv: String,
    /** doc */ @CompileTimeConstant val documented: String,
    @CompileTimeConstant
    val nextLine: String,
)

fun adv4(q: String, w: WithDefault, n: Int, b: Boolean) {
    LoggerAlias(q)
    lg(PrivObj.inPriv)
    lg(w.dflt)
    withBlock { }
    lgB(q == "a")
    lgB(b)
    lgB(!b)
    lgB(b && true)
    lgB(n > 0)
    lgB(q is String)
    lgAny(q)
    lgAny(n)
    lgAny(null)
    lgAny(n.toLong())
    lgAny(1L + n)
    lgAny(n shl 1)
    lgAny(n.inv())
    lgAny(n++)
    try {
    } catch (ex: Exception) {
        lgAny(ex)
    }
    lg("""raw $q""")
    lg("a" + 'b')
    lg("x" + n)
    lg("x" + (n + 1))
    lg("$n")
}

class Recv {
    val name = "r"
    fun String.inner() {
        lg(this)
        lg(length.toString())
        lg(name)
    }
}

object Consts {
    const val C = "c"
    val V = "v"
    @JvmStatic val S = "s"
}

fun qualified() {
    lg(Consts.C)
    lg(Consts.V)
    lg(Consts.S)
    lg(test.pkg.Consts.V)
    lg(test.pkg.Consts.C)
    lg(topValX)
}

val topValX get() = "g"
