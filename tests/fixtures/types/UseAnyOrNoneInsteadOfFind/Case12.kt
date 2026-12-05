package c12

fun f(l: List<Int>) {
    val a = l.firstOrNull() != null
    val b = l.lastOrNull() == null
    val c = l.find { it > 1 } !== null
    val d = l.find { it > 1 } === null
    val e = (l.find { it > 1 }) != null
    val g = l.find { it > 1 } != (null)
    val h = l.find { it > 1 } != 3
    val i = l.find { it > 1 } == l.firstOrNull()
}
