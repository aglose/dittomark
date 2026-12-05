package c1

val xsArray = intArrayOf(1)
fun foo(vararg xs: Int) {}
val testVal = foo(xs = *xsArray)
