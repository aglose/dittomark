package c29

fun f(l: List<Int>) {
    l.map { `it` }
    l.map { x -> x }.map { it }.filter { it > 1 }
    l.map { it }.map { it }
    val r = l.map { it }
    val s = l.asSequence().map { it }.toList()
}
