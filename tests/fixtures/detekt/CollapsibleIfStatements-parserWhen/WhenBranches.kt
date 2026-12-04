package cases

// Issues 28, 38: an `if` without `else` in a `when` branch leaves the `else ->` to the `when`.
fun ifInWhen(a: Boolean, b: Boolean, x: Int) {
    when {
        a -> if (b) println()
        else -> println()
    }
    when (x) {
        1 -> if (a) { if (b) println(1) }
        else -> print(0)
    }
    when (x) {
        1 -> if (a) print(1)
        else -> print(0)
    }
}

// Issues 29, 37, 39: braces in a branch are a block, unless they have parameters.
fun bodies(a: Boolean, x: Int) {
    val g = if (a) { y: Int -> y } else { (p, q): Pair<Int, Int> -> p }
    when (x) {
        1 -> { y: Int -> print(y) }
        2 -> { (y, z): Pair<Int, Int> -> print(y + z) }
        3 -> @Suppress("x") { print(3) }
        4 -> l@{ print(4) }
        else -> {}
    }
    if (a) @Suppress("x") { print(5) } else l@{ print(6) }
    for (i in 0..x) @Suppress("x") { print(i) }
    while (a) l@{ print(7) }
    println(g)
}
