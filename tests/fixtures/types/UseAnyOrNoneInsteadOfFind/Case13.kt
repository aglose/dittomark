package c13

fun f(l: List<Int>?) {
    val a = l?.find { it > 1 } != null
    val b = l?.firstOrNull() == null
    val c = l?.map { it }?.find { it > 1 } != null
    val d = l.orEmpty().find { it > 1 } == null
}
