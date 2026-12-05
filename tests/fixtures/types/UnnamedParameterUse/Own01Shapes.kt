package own01

fun longInt(a: Long, b: Int) = Unit
fun longLong(a: Long, b: Long) = Unit
fun shortInt(a: Short, b: Int) = Unit
fun anyAny(a: Any, b: Any) = Unit
fun numInt(a: Number, b: Int) = Unit
fun seqStr(a: CharSequence, b: String) = Unit
fun strNull(a: String?, b: String?) = Unit
fun <T> gen(a: T, b: T) = Unit
fun <T> genList(a: List<T>, b: List<T>) = Unit
fun listsOf(a: List<String>, b: List<Any>) = Unit
fun intDouble(a: Int, b: Double) = Unit
fun three(a: Int, b: Int, c: String) = Unit
fun lambdas(a: () -> Unit, b: () -> Unit) = Unit
fun withDefault(a: Int, b: Int = 0, c: Int = 1) = Unit

class Op {
    operator fun invoke(a: Int, b: Int) = Unit
}

class Ctor(val a: Int, val b: Int)

class Holder(val op: Op, val f: (Int, Int) -> Unit)

fun Int.ext(a: Int, b: Int) = Unit

fun overloaded(a: Int, b: Int) = Unit
fun overloaded(a: String, b: String) = Unit

fun test(x: Int, y: Int, s: String, t: String, n: String?, op: Op, h: Holder, block: (Int, Int) -> Unit, l: List<String>, m: Map<String, Int>, sb: StringBuilder) {
    longInt(1, 2)
    longLong(1, 2)
    longLong(1, x.toLong())
    shortInt(1, 2)
    anyAny(1, 2)
    anyAny(1, "a")
    anyAny(x, s)
    numInt(1, 2)
    numInt(x, y)
    seqStr(s, t)
    seqStr("a", "b")
    strNull(null, n)
    strNull(s, n)
    strNull(null, null)
    gen(1, "a")
    gen(x, y)
    gen(1, 2)
    genList(listOf(1), listOf(2))
    genList(l, l)
    listsOf(l, l)
    intDouble(1, 2.0)
    three(x, y, s)
    three(1, 2, "s")
    three(x, x, s)
    lambdas({}, {})
    withDefault(x, y)
    withDefault(x)
    withDefault(x, c = y)
    withDefault(a = x, y)
    withDefault(x, b = y, c = 3)
    op(x, y)
    h.op(x, y)
    h.f(x, y)
    block(x, y)
    Ctor(x, y)
    Ctor(1, 2)
    x.ext(x, y)
    3.ext(4, 5)
    overloaded(x, y)
    overloaded(s, t)
    maxOf(x, y)
    minOf(x, y, 3)
    l.subList(0, 1)
    s.substring(0, 1)
    s.replace("a", "b")
    s.replace('a', 'b')
    m.getOrDefault("a", 1)
    sb.insert(0, "a")
    sb.append(s, 0, 1)
    String.format("%s", s)
    Pair(1, 2)
    Pair(x, s)
    Pair(1L, 2)
    Triple(x, y, x)
    mapOf("a" to 1, "b" to 2)
    listOf(x, y)
    arrayOf(s, t)
    check(x > y) { "no" }
    require(x > 0)
    Thread(Runnable { }, "name")
    s.padStart(3, ' ')
    s.removeRange(0, 1)
    (x + y).coerceIn(0, 10)
    x.coerceIn(0, 10)
    x.coerceAtLeast(y)
    l.take(x).drop(y)
    l.joinToString(", ", "[", "]")
    s.split(",", ";")
    s.startsWith(t, true)
    s.regionMatches(0, t, 0, 1)
    if (x > 0) three(y, x, s) else Unit
    three(if (x > 0) 1 else 2, y, s)
    longLong(if (x > 0) 1 else 2, 3)
    longLong(x.toLong(), 3)
}
