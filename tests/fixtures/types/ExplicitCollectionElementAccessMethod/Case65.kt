package c65

fun act(a: () -> Unit) = a()
fun <R> res(a: () -> R): R = a()
fun anyRes(a: () -> Any?) = a()
fun nullable(a: () -> String?) = a()
fun withRecv(m: MutableMap<String, Int>, a: MutableMap<String, Int>.() -> Unit) = m.a()
fun oneArg(a: (Int) -> Unit) = a(1)
fun twoLambdas(a: () -> Unit, b: () -> Unit) { a(); b() }

fun f(m: MutableMap<String, Int>, l: MutableList<Int>) {
    act { m.put("a", 1) }
    act { m.put("a", 1); m.put("b", 2) }
    res { m.put("a", 1) }
    anyRes { m.put("a", 1) }
    nullable { null }
    withRecv(m) { put("a", 1) }
    oneArg { m.put("a", it) }
    oneArg { x -> m.put("a", x) }
    twoLambdas({ m.put("a", 1) }, { m.put("b", 2) })
    act { l.set(0, 1) }
    res { l.set(0, 1) }
    anyRes { l.set(0, 1) }
    run { m.put("a", 1) }
    m.run { put("a", 1) }
    m.apply { put("a", 1) }
    m.also { it.put("a", 1) }
    m.let { it.put("a", 1) }
    with(m) { put("a", 1) }
    listOf(1).forEach { m.put("a", it) }
    listOf(1).map { m.put("a", it) }
    listOf(1).forEach { m.put("a", it); println() }
    val lam: () -> Unit = { m.put("a", 1) }
    val lam2: () -> Int? = { m.put("a", 1) }
    val lam3 = { m.put("a", 1) }
    Thread { m.put("a", 1) }
    Runnable { m.put("a", 1) }
}
