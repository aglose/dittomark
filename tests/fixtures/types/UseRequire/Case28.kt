package c28

fun f(a: Int) {
    if (a > 0) throw IllegalArgumentException(foo(IllegalArgumentException("inner")))
}

fun foo(e: Exception) = e.message ?: ""
