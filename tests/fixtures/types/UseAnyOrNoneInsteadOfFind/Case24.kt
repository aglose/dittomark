package c24

fun f(l: java.util.ArrayList<Int>, q: java.util.LinkedList<String>, st: java.util.Optional<String>) {
    val a = l.find { it > 1 } != null
    val b = q.firstOrNull() == null
    val c = l.stream().findFirst() != null
}
