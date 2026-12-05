package c19

fun f(a: Array<Int>, c: Collection<Int>, i: Iterable<Int>, r: IntRange, m: Map<String, Int>, s: Set<Int>, ms: MutableSet<Int>, ml: MutableList<Int>, q: Sequence<Int>) {
    a.map { it }
    c.map { it }
    i.map { it }
    r.map { it }
    m.map { it }
    s.map { it }
    ms.map { it }
    ml.map { it }
    q.map { it }
    q.map { println(); it }
    s.map { println(); it }
}
