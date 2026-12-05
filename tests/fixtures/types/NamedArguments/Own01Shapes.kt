package own01

fun four(a: Int, b: Int, c: Int, d: Int) = a + b + c + d
fun fourV(a: Int, b: Int, c: Int, vararg d: Int) = a + b + c + d.size
fun fourL(a: Int, b: Int, c: Int, d: () -> Unit) = a + b + c

class Box(val a: Int, val b: Int, val c: Int, val d: Int)

open class Base(a: Int, b: Int, c: Int, d: Int)

class Sub : Base(1, 2, 3, 4) {
    constructor(x: Int) : this()
    constructor() : super(1, 2, 3, 4)
}

enum class E(val a: Int, val b: Int, val c: Int, val d: Int) {
    A(1, 2, 3, 4),
}

annotation class Ann(val a: Int, val b: Int, val c: Int, val d: Int)

@Ann(1, 2, 3, 4)
fun annotated() = Unit

fun Int.ext(a: Int, b: Int, c: Int, d: Int) = this

fun test(x: Int, block: (Int, Int, Int, Int) -> Unit, sb: StringBuilder, arr: IntArray) {
    four(1, 2, 3, 4)
    four(four(1, 2, 3, 4), 2, 3, 4)
    four(a = four(1, 2, 3, 4), b = 2, c = 3, d = 4)
    four(1, b = 2, c = 3, d = 4)
    four(a = 1, 2, 3, 4)
    fourV(1, 2, 3, 4, 5)
    fourV(1, 2, 3, *arr)
    fourV(1, 2, 3, d = intArrayOf(1))
    fourL(1, 2, 3) { }
    fourL(1, 2, 3, { })
    fourL(1, 2, 3) { four(1, 2, 3, 4) }
    listOf(1, 2, 3, 4)
    Box(1, 2, 3, 4)
    x.ext(1, 2, 3, 4)
    block(1, 2, 3, 4)
    block.invoke(1, 2, 3, 4)
    sb.insert(0, charArrayOf('a'), 0, 1)
    String.format("%s %s %s", "a", "b", "c")
    "abc".regionMatches(0, "b", 0, 1)
    Triple(1, 2, 3)
    run { four(1, 2, 3, 4) }
    if (x > 0) four(1, 2, 3, 4) else 0
}
