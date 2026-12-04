package cases

fun adv(a: Int, b: Int, r: IntRange) {
    (a `until` b).forEach { println(it) }
    (a until b).`forEach` { println(it) }
    (a until b).forEach(::println)
    (a until b)
        // comment
        .forEach { println(it) }
    /* before */ (1..10).forEach { println(it) }
    (/* inside */ 1..10).forEach { println(it) }
    (1../* mid */10).forEach { println(it) }
    l@ (1..10).forEach { println(it) }
    (l@ (1..10)).forEach { println(it) }
    ((1..10).step(2)).forEach { println(it) }
    ((1..10) step 2).forEach { println(it) }
    (1..10 step 2).forEach { println(it) }
    (10 downTo 1 step 2).forEach { println(it) }
    (1.rangeTo(10) step 2).forEach { println(it) }
    (1.0..2.0).forEach { println(it) }
    ('a'..'z').forEach { println(it) }
    ("a".."z").forEach { println(it) }
    (a .. b).forEach { println(it) }
    (a..<b).reversed().forEach { println(it) }
    (a ..< b).forEach { println(it) }
    1.rangeTo(10).forEach { println(it) }
    1.rangeUntil(10).forEach { println(it) }
    (1 rangeUntil 10).forEach { println(it) }
    r.forEach { println(it) }
    (1..10).forEachIndexed { i, x -> println(i + x) }
    (1..10).onEach { }.forEach { println(it) }
    (1..10).forEach { }
    val x = (1..10).forEach { println(it) }
}

class InClass {
    init {
        (1..10).forEach { println(it) }
    }
    val p get() = (1..10).forEach { println(it) }
    fun f(x: Unit = (1..10).forEach { println(it) }) = "${(1..10).forEach { println(it) }}"
    companion object {
        val c = object { fun g() = (0 until 3).forEach { println(it) } }
    }
}

enum class En(val u: Unit) {
    A((1..2).forEach { println(it) })
}

fun suppressed() {
    @Suppress("ForEachOnRange")
    val a = (1..10).forEach { println(it) }
    @Suppress("ForEachOnRange") (1..10).forEach { println(it) }
    (@Suppress("ForEachOnRange") (1..10)).forEach { println(it) }
    (1..10).forEach @Suppress("ForEachOnRange") { println(it) }
    val é = "😀"; (1..10).forEach { println(it) }
}
