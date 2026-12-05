package c25

fun f(l: List<Int>) {
    val a = l.find { it > 1 }
    val b = a != null
    val c = l.find { it > 1 } as Int? != null
    val d = l.find { it > 1 }!! != null
    val e = l.find { it > 1 } ?: null
    val g = l.find { it > 1 } == null || l.isEmpty()
    val h = l.find { it > 1 } == null == true
}
