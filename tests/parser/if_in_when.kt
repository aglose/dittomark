// Issues 28 and 38: an `if` without `else` in a when branch leaves the `else` to the next entry.
fun f(a: Boolean, x: Int) {
    when {
        a -> if (a) println()
        else -> println()
    }
    when (x) {
        1 -> if (a) print(1)
        else -> print(0)
    }
}
