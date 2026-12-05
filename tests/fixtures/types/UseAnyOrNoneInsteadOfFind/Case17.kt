package c17

fun f(l: List<Int>, o: Any?) {
    val a = o.let { l.find { it > 1 } } != null
    val b = l.let { find { it > 1 } } == null
    val c = l.run { firstOrNull() } != null
    val d = null != l.let { it.lastOrNull() }
}

fun List<Int>.g() = find { it > 1 } == null
