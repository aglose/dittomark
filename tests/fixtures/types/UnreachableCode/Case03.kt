package c3

fun f(ints: List<Int>): List<Int> {
    return ints.map f@{
        if (it == 0) {
            return@f 0
            println()
        }
        return@f 1
    }
}
