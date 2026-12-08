package test.pkg

import com.google.errorprone.annotations.CompileTimeConstant

fun s(@CompileTimeConstant v: String) {}
fun i(@CompileTimeConstant v: Int) {}
fun b(@CompileTimeConstant v: Boolean) {}

class Box(param: String) {
    val fromInit = s(param)
    init {
        s(param)
        s("x$param")
    }
}

open class Base {
    open fun log(@CompileTimeConstant m: String) {}
}

class Sub : Base() {
    override fun log(m: String) {}
}

fun operands(x: Int, flag: Boolean, str: String, pair: Pair<String, String>, sub: Sub, base: Base) {
    i(x * 0)
    i(0 * x)
    i(x and 0)
    i(x - x)
    i(x / 1)
    i(x % 2)
    i((x + 1) * 2)
    i(-(x))
    b(flag || true)
    b(true || flag)
    b(flag && false)
    b(!flag)
    b(x == 1)
    b(flag)
    s("" + str)
    s(str + "")
    s("a" + "b" + str)
    s("a" + ("b" + str))
    s("${"$str"}")
    s("${str.length}")
    s("a${x}")
    s("a${x + 1}")
    s(str + 1)
    try {
    } catch (e: Exception) {
        s(e.toString())
        s("$e")
    }
    val (a, c) = pair
    s(a)
    pair.let { (p, q) -> s(p) }
    listOf(1).map { n -> i(n) }
    listOf(1).map { i(it * 2) }
    sub.log(str)
    base.log(str)
    s(str!!)
    s(str ?: "")
}
