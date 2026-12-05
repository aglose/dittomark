package c6

fun f(ints: List<Int>) {
    ints.forEach {
        if (it == 0) return@forEach
        println()
    }
}
