package c8

fun f(i: Int) {
    if (i == 0) {
        println(i)
        throw IllegalArgumentException()
    }
    println()
}
