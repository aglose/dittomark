package c22

fun f(l: List<Int?>, nested: List<List<Int>>) {
    val a = l.find { it == null } != null
    val b = l.firstOrNull() == null
    val c = nested.firstOrNull()?.firstOrNull() != null
    val d = nested.flatten().find { it > 1 } == null
    val e = nested.find { it.find { x -> x > 1 } != null } != null
}
