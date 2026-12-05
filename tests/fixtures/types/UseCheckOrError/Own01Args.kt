package own01

class Holder(val text: String, val maybe: String?, val any: Any, val n: Int)

fun str(): String = ""
fun maybeStr(): String? = null
fun <T> id(x: T): T = x
fun cause(): Throwable = Exception()

fun args(h: Holder, e: Exception, s: String, ms: String?, vararg rest: String) {
    throw IllegalStateException(s)
    throw IllegalStateException(ms)
    throw IllegalStateException(h.text)
    throw IllegalStateException(h.maybe)
    throw IllegalStateException(h.any)
    throw IllegalStateException(h.n)
    throw IllegalStateException(e.message)
    throw IllegalStateException(e.message ?: "")
    throw IllegalStateException(e.message.orEmpty())
    throw IllegalStateException(e.toString())
    throw IllegalStateException(e)
    throw IllegalStateException(e.cause)
    throw IllegalStateException(cause())
    throw IllegalStateException(str())
    throw IllegalStateException(maybeStr())
    throw IllegalStateException(id(s))
    throw IllegalStateException(id("a"))
    throw IllegalStateException("a" + s)
    throw IllegalStateException("a" + 1)
    throw IllegalStateException(s + 1)
    throw IllegalStateException(1.toString())
    throw IllegalStateException("$s")
    throw IllegalStateException(message = "x")
    throw IllegalStateException(message = s)
    throw IllegalStateException(cause = e)
    throw IllegalStateException(null)
    throw IllegalStateException(1)
    throw IllegalStateException("a", e)
    throw IllegalStateException(s, null)
    throw IllegalStateException(*rest)
    throw IllegalStateException(if (s.isEmpty()) "a" else "b")
    throw IllegalStateException(if (s.isEmpty()) "a" else null)
    throw IllegalStateException(when { s.isEmpty() -> "a"; else -> "b" })
    throw IllegalStateException(s.length.toString())
    throw IllegalStateException(rest.joinToString())
    throw IllegalStateException(String.format("%s", s))
    throw IllegalStateException(ms!!)
    throw IllegalStateException(ms ?: "x")
    throw IllegalStateException(unknown())
    throw IllegalStateException(h.unknownField)
    throw IllegalStateException({ "x" }())
    throw IllegalStateException(s::length)
    throw IllegalStateException(rest[0])
    throw IllegalStateException(s[0])
    throw IllegalStateException(s[0].toString())
    throw IllegalStateException(StringBuilder().toString())
    throw IllegalStateException(StringBuilder())
    throw IllegalStateException(s) { "x" }
}

fun shapes(a: Int, e: Exception) {
    throw (IllegalStateException())
    throw foo(IllegalStateException())
    throw if (a > 0) IllegalStateException() else Exception()
    throw if (a > 0) Exception() else IllegalStateException()
    throw e
    throw e.also { IllegalStateException() }
    throw Exception().also { IllegalStateException() }
    throw kotlin.IllegalStateException("x")
    throw java.lang.IllegalStateException("x")
    throw a.IllegalStateException()
    throw IllegalStateException().apply { initCause(e) }
    throw IllegalStateException("a" + IllegalStateException("b"))
    throw IllegalStateException(run { throw IllegalStateException("inner") })
    throw IllegalStateException().also { throw IllegalStateException() }
    throw MyState()
    throw IllegalStateExceptionX()
    throw XIllegalStateException()
    throw ISE()
    throw Alias("x")
    throw error("x")
}

fun foo(x: Exception): Exception = x

class MyState : IllegalStateException()
class IllegalStateExceptionX : Exception()
class XIllegalStateException : Exception()
typealias ISE = IllegalStateException
typealias Alias = IllegalStateException
fun IllegalArgumentException(a: Int) = IllegalStateException()

fun lambdas(a: Int) {
    run { throw IllegalStateException() }
    run { throw IllegalStateException("x") }
    run {
        println()
        throw IllegalStateException("x")
    }
    run { _ -> throw IllegalStateException("x") }
    listOf(1).forEach { throw IllegalStateException() }
    val f = { throw IllegalStateException("x") }
    val g: () -> Unit = fun() { throw IllegalStateException("x") }
    val h: () -> Unit = fun() = throw IllegalStateException("x")
    val i = { a: Int -> if (a > 0) throw IllegalStateException() }
    val j = { if (a > 0) { throw IllegalStateException() } }
    val k = { (throw IllegalStateException()) }
    val m = {
        // comment
        throw IllegalStateException()
    }
    val n = { { throw IllegalStateException() } }
    run { run { throw IllegalStateException() } }
}

fun exprBodies(a: Int): Nothing = throw IllegalStateException("x")
fun blockBody(a: Int): Nothing { throw IllegalStateException() }
val prop: String get() = throw IllegalStateException()
val elvis: String = System.getenv("x") ?: throw IllegalStateException("missing")
fun whenBranch(a: Int) = when (a) {
    1 -> "a"
    else -> throw IllegalStateException("x")
}
fun tryCatch() {
    try {
        println()
    } catch (e: Exception) {
        throw IllegalStateException("wrapped")
    } finally {
        throw IllegalStateException()
    }
}
fun conditional(a: Int) {
    if (a > 0) throw IllegalStateException("x")
    if (a < 0) { throw IllegalStateException("x") } else throw IllegalStateException()
    while (true) throw IllegalStateException()
    for (i in 1..2) throw IllegalStateException()
}
class Init {
    init {
        throw IllegalStateException("x")
    }
    constructor() {
        throw IllegalStateException()
    }
}
