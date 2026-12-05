package own01

import java.io.IOException

class Custom : IOException()
class NotThrowable

fun args(e: Exception, t: Throwable?, c: Custom, s: String, a: Any, n: NotThrowable, err: Error, th: Throwable) {
    error(e)
    error(t)
    error(c)
    error(s)
    error(a)
    error(n)
    error(err)
    error(e.cause)
    error(e.message)
    error(e.cause!!)
    error(message = e)
    error(IllegalStateException())
    error(IllegalStateException("x"))
    error(RuntimeException("x", e))
    error(e.toString())
    error(th)
    error((e))
    error(if (s.isEmpty()) e else th)
    error(e, "second")
    error()
    kotlin.error(e)
    error(java.lang.Exception())
    error(e.cause ?: e)
}

fun casts(e: Exception, a: Any) {
    error(e as Throwable)
    error(a as Throwable)
    error(a as? Throwable)
    error(a as String)
}

fun <T : Throwable> generic(x: T, y: T?) {
    error(x)
    error(y)
}

fun <T> unbounded(x: T) {
    error(x)
}

fun <T> smart(x: T) {
    if (x is Throwable) {
        error(x)
    }
}

fun smartAny(a: Any) {
    if (a is Throwable) {
        error(a)
    }
    if (a is String) {
        error(a)
    }
}

fun nothingArg(): Nothing {
    error(throw IllegalStateException())
}

fun lambdas(e: Exception) {
    run { error(e) }
    listOf(1).forEach { error(e) }
    val f = { error(e) }
    val g: () -> Nothing = { error(e) }
}

class WithMember(val e: Exception) {
    fun error(x: Any): Nothing = throw IllegalStateException()
    fun f() {
        error(e)
        this.error(e)
        kotlin.error(e)
    }
}

class WithExtension(val e: Exception) {
    fun f() {
        error(e)
    }
}

fun WithExtension.error(x: Any): Nothing = throw IllegalStateException()

fun localFun(e: Exception) {
    fun error(x: Any): Nothing = throw IllegalStateException()
    error(e)
}

fun localVar(e: Exception, error: (Any) -> Nothing) {
    error(e)
}

fun nested(e: Exception) {
    error(error(e))
    error(listOf(e))
}
