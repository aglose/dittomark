package c18

class Mine {
    fun find(p: (Int) -> Boolean): Int? = null
    fun firstOrNull(): Int? = null
}

fun f(m: Mine, l: List<Int>) {
    val a = m.find { it > 1 } != null
    val b = m.firstOrNull() == null
    val c = l.find { it > 1 } != null
}
