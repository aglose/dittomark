package fixture

fun cases(x: Int): Int {
    val a = when (x) {
        1 -> 10
        2 -> 20
        else -> 30
    }
    val b = when (x) {
        1 -> { 10 }
        2 -> 20
        else -> 30
    }
    val c = when (x) {
        1 ->
            10
        2 -> 20
        else -> 30
    }
    val d = when (x) {
        1 -> listOf(
            10,
        ).size
        2 -> 20
        else -> 30
    }
    val e = when (x) {
        1 -> // comment
            10
        2 -> /* block */ 20
        else -> 30
    }
    val f = when (x) {
        1 -> /* block */ 10
        2 -> { 20 }
        else -> 30
    }
    val g = when {
        x == 1 -> {
            10
        }
        else -> 30
    }
    val h = when (x) { 1 -> 10; 2 -> { 20 }; else -> 30 }
    val i = when (x) {
        1 -> 10 // trailing
        2 -> 20
        else -> 30
    }
    val j = when (x) {
        1 -> """
            raw
        """.length
        else -> 30
    }
    when (x) {
        1 -> {}
        else -> return 1
    }
    return a + b + c + d + e + f + g + h + i + j
}
