package c14

fun f(l: List<Int>) {
    val a = l.map { it + 1 }.find { it > 1 } != null
    val b = l.filter { it > 0 }.firstOrNull { it > 1 } == null
    val c = l.asSequence().lastOrNull { it > 1 } != null
    val d = l.first { it > 1 } != null
    val e = l.singleOrNull { it > 1 } != null
    val g = l.indexOfFirst { it > 1 } != -1
    val h = l.maxOrNull() != null
}
