// Cases beyond the Spec: every place a destructuring declaration can stand, where the finding
// starts, what counts as an entry.

data class Six(val a: Int, val b: Int, val c: Int, val d: Int, val e: Int, val f: Int)
data class Seven(val a: Int, val b: Int, val c: Int, val d: Int, val e: Int, val f: Int, val g: Int)

fun places(six: Six, seven: Seven, list: List<Six>, map: Map<Six, Seven>) {
    val (a, b, c, d, e, f) = six
    var (a1, b1, c1, d1, e1, f1, g1) = seven
    for ((a2, b2, c2, d2, e2, f2) in list) println(a2)
    for ((a3, b3, c3, d3, e3) in list) println(a3)
    list.forEach { (a4, b4, c4, d4, e4, f4) -> println(a4) }
    list.forEach { (a5, b5, c5, d5, e5) -> println(a5) }
    map.forEach { (a6, b6, c6, d6, e6, f6), (a7, b7, c7, d7, e7, f7, g7) -> println(a6 + a7) }
    list.forEachIndexed { index, (a8, b8, c8, d8, e8, f8) -> println(index + a8) }
    val lambda = { (a9, b9, c9, d9, e9, f9): Six -> a9 }
    val function = fun(six: Six) { val (x1, x2, x3, x4, x5, x6) = six }
}

fun entries(six: Six, seven: Seven) {
    val (_, _, _, _, _, _) = six
    val (a, _, c, _, e, _, g) = seven
    val (a1: Int, b1: Int, c1: Int, d1: Int, e1: Int, f1: Int) = six
    val (
        a2,
        b2,
        c2,
        d2,
        e2,
        f2,
    ) = six
    val (a3, b3, c3, d3, e3) = six
    val (a4) = six
}

fun starts(six: Six, list: List<Six>) {
    // A plain comment above a local declaration does not belong to it.
    val (a, b, c, d, e, f) = six

    /** A doc comment does. */
    val (a1, b1, c1, d1, e1, f1) = six

    /* block */ val (a2, b2, c2, d2, e2, f2) = six

    /** doc */ val (a3, b3, c3, d3, e3, f3) = six

    /** A doc comment, */
    // then a plain one.
    val (a4, b4, c4, d4, e4, f4) = six

    @Suppress("UNUSED_VARIABLE")
    val (a5, b5, c5, d5, e5, f5) = six

    @Suppress("UNUSED_VARIABLE") val (a6, b6, c6, d6, e6, f6) = six

    // A comment, then an annotation.
    @Suppress("UNUSED_VARIABLE")
    val (a7, b7, c7, d7, e7, f7) = six

    println(); val (a8, b8, c8, d8, e8, f8) = six

    for (/** doc */ (a9, b9, c9, d9, e9, f9) in list) println(a9)
    list.forEach { /** doc */ (a10, b10, c10, d10, e10, f10) -> println(a10) }
    list.forEach {
        // comment
        (a11, b11, c11, d11, e11, f11) ->
        println(a11)
    }
}

@Suppress("DestructuringDeclarationWithTooManyEntries")
fun suppressed(six: Six) {
    val (a, b, c, d, e, f) = six
}

fun suppressedDeclaration(six: Six) {
    @Suppress("DestructuringDeclarationWithTooManyEntries")
    val (a, b, c, d, e, f) = six
}
