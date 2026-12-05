package c23

fun <T : Comparable<T>> f(l: List<T>, t: T) {
    val a = l.find { it > t } != null
    val b = l.firstOrNull() == null
}

fun <T> g(l: Collection<T>, i: Iterable<T>, s: Sequence<T>) {
    val a = l.find { it != null } != null
    val b = i.firstOrNull() == null
    val c = s.find { it != null } == null
    val d = s.lastOrNull() != null
}
