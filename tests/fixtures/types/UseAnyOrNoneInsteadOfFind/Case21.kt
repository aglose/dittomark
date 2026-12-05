package c21

fun f(l: List<Int>) {
    val a = kotlin.collections.listOf(1).find { it > 1 } != null
    val b = if (l.find { it > 1 } != null) 1 else 2
    when {
        l.firstOrNull { it > 1 } == null -> println()
        else -> println()
    }
    while (l.lastOrNull() != null) { break }
}
