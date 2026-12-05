package c13

fun test() {
    listOf(1, 2, 3)
        .filter { it > 1 }
        .map { it + 1 }
}
