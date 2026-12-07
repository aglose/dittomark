package test.pkg

fun chainAndLists(xs: List<Int>): List<Int> {
    val r =
        xs
            .filter { it > 0 }
            .map { it * 2 }
            .sorted()
            .take(5)
    val a =
        listOf(
            1,
            2,
            3,
        )
    return r + a
}

fun wrapParams(
    a: Int,
    b: Int,
    c: Int,
): Int {
    val sum = a + b + c
    return sum
}
