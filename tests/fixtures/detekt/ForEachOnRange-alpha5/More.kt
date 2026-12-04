package cases

import kotlinx.coroutines.GlobalScope as GS
import java.lang.Integer as Int2

class Foo {
    fun bar() {}
    fun baz(): Foo = this
    var x = 1
}

// --- ForEachOnRange ---
fun forEach2(a: Int, b: Int, x: Any, range: IntRange) {
    (1..10).forEach<Int> { println(it) }
    (1..10)
        .forEach { println(it) }
    1..10.forEach { println(it) }
    (a..b step 2).reversed().forEach { println(it) }
    a.b.rangeTo(1).forEach { println(it) }
    (1 rangeTo 10).forEach { println(it) }
    (1..10).asSequence().forEach { println(it) }
    (1..10)!!.forEach { println(it) }
    (1 in 1..10).forEach { println(it) }
    (1..10 in x).forEach { println(it) }
    (a + 1..10).forEach { println(it) }
    (1..10 to 2).forEach { println(it) }
    foo(1..10).forEach { println(it) }
    (1..10).forEach
    (1..10)::forEach
    (1..10).map { it }.forEach { println(it) }
    (1..10).let { r -> r.forEach { println(it) } }
    range.also { (1..10) }.forEach { println(it) }
    (1..10).forEach { i -> (1..i).forEach { j -> println(j) } }
    listOf(1..10).forEach { println(it) }
    (1..10).rangeTo.forEach { println(it) }
    (range.rangeTo)(3).forEach { println(it) }
    (@Suppress("x") (1..10)).forEach { println(it) }
    (1..10).toList().forEach { println(it) }
    ((1..10)).reversed().reversed().reversed().forEach { println(it) }
    (1..10 == range).forEach { println(it) }
    (range == 1..10).forEach { println(it) }
    (-(1..10)).forEach { println(it) }
    ((1..10) as IntRange).forEach { println(it) }
    ((1..10) as IntRange).reversed().forEach { println(it) }
    (1..10)[0].forEach { println(it) }
    (1..10).until.forEach { println(it) }
    1.until(10).forEach { println(it) }
    1.`until`(10).forEach { println(it) }
    until(10).forEach { println(it) }
    a.downTo(b).forEach { println(it) }
    a.downTo<Int>(b).forEach { println(it) }
    a?.rangeTo(b).forEach { println(it) }
    a.rangeTo(b)?.forEach { println(it) }
    (1..<10).forEach(action = { println(it) })
    for (i in 1..10) { (i..10).forEach { println(it) } }
}
