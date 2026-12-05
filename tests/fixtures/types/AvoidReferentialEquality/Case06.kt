package c6

fun <T : Any> same(one: T, two: T): Boolean = one === two
val b = same("this", "that")
