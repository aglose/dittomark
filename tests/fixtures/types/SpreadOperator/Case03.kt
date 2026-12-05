package c3

fun foo(vararg xs: Int) {}
val testVal = foo(xs = *intArrayOf(1))
