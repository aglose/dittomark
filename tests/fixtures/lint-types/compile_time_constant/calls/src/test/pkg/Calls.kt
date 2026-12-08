package test.pkg

import com.google.errorprone.annotations.CompileTimeConstant

const val CONST = "c"
val topVal = "t"
var topVar = "v"

object Holder {
    const val NAME = "n"
    val plain = "p"
    @JvmField val field = "f"
}

fun log(@CompileTimeConstant msg: String) {}
fun logInt(@CompileTimeConstant n: Int) {}
fun two(a: String, @CompileTimeConstant b: String) {}
fun logAll(vararg @CompileTimeConstant msgs: String) {}
fun logList(@CompileTimeConstant list: List<String>) {}

fun forward(@CompileTimeConstant p: String, q: String) {
    log(p)
    log(q)
}

fun calls(param: String, n: Int) {
    log("literal")
    log(CONST)
    log(Holder.NAME)
    log(Holder.plain)
    log(Holder.field)
    log(topVal)
    log(topVar)
    log(param)
    log("a" + "b")
    log("a" + CONST)
    log("a" + param)
    log("a$CONST")
    log("a$param")
    log("""raw""")
    log(param.toString())
    log((param))
    log(if (n > 0) "a" else "b")
    log(if (n > 0) "a" else param)
    log(when (n) { 1 -> "a"; else -> "b" })
    val local = "x"
    log(local)
    var localVar = "y"
    log(localVar)
    val computed = param + "z"
    log(computed)
    logInt(1)
    logInt(1 + 2)
    logInt(n)
    logInt(-1)
    logInt(n + 1)
    two(param, "ok")
    two("ok", param)
    two(b = param, a = "x")
    logAll("a", "b")
    logAll("a", param)
    logList(listOf("a", "b"))
    logList(listOf("a", param))
    logList(emptyList())
    logList(listOf())
    log(String.format("%s", "a"))
    log(null ?: "x")
}
