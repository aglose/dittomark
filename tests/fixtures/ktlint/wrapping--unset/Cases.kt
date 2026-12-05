package cases

fun a() { foo()
    bar() }

fun b() { // comment
    foo()
}

fun c() {
    foo() }

val d = listOf(1).map { foo()
    bar() }

val e = listOf(1).map { x -> foo()
    bar() }

val f = listOf(1).map { x ->
    foo() }

val g = foo(1,
    2)

val h = foo(
    1, 2)

val i = foo({
    1
})

val j = foo(object : Runnable {
    override fun run() {}
})

fun k() {
    if (a &&
        b) {
        foo()
    }
    if (
        a &&
            b
    ) {
        foo()
    }
    while (a ||
        b) {
        foo()
    }
    for (i in listOf(1,
        2)) {
        foo()
    }
    for (i in 0..
        10) {
        foo()
    }
}

class L : A,
    B, C

class M :
    A, B()

class N(
    val a: Int,
) : A, B,
    C

val o = foo(a, bar(
    1,
), c)

fun p(a: Int, b: (
    Int,
) -> Unit, c: Int) {}

val q: Map<String,
    Int> = mapOf()

fun <T,
    R> r() {}

val s = when (x) {
    1 -> foo(
        1,
    )
    2 -> a +
        b
    3 ->
        c
    else -> if (y) {
        1
    } else {
        2
    }
}

val t = """
    abc
    def""".trimIndent()

val u = """
    abc
    """.trimIndent()

val v = """
    abc""".trimMargin()

val w = """
    abc"""

val x = "${listOf(1).map { foo()
    bar() }}"

val y = arr[1,
    2]

val z = foo(1, /* c */
    2)

val aa = foo(1, // c
    2)

fun bb(
    a: Int, b: Int,
    c: Int
) {}

fun cc() = listOf(1).map { it }.filter { it > 0 }.firstOrNullWithAVeryLongName { someVeryLongPredicate(it) }
