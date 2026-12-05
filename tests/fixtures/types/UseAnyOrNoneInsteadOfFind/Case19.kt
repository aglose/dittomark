package c19

fun List<Int>.find(p: (Int) -> Boolean, extra: Int): Int? = null

fun f(l: List<Int>) {
    val a = l.find { it > 1 } != null
    val b = l.find({ it > 1 }, 3) != null
}
