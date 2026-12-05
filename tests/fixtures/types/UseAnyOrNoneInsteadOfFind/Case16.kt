package c16

fun f(l: List<Int>, x: Boolean) {
    val a = x && l.find { it > 1 } != null
    val b = l.find { it > 1 } != null && x
    val c = (l.find { it > 1 } != null) || x
    val d = l.find { it > 1 }?.let { it + 1 } != null
    val e = l.find { it > 1 }.toString() == null
    val g = foo(l.find { it > 1 }) != null
    val h = (l.find { it > 1 } ?: 3) != null
}

fun foo(x: Int?) = x
