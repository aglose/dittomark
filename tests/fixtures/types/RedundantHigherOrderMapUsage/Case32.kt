package c32

fun f(l: List<Int>, s: Set<Int>, q: Sequence<Int>) {
    l.map { println(it); it }
    s.map { println(it); it }
    q.map { println(it); it }
    l.map { }
    l.map { return@map }
}
