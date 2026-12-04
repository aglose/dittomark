// Cases beyond the Spec: branches detekt does not count, where the keywords are, what makes an
// `if` multi-line.

fun elseIsQualifiedOrBinary(a: Boolean, c: String?, d: String, n: Int) {
    var x = 0
    // A brace-less `else` that is a qualified or binary expression is not a branch.
    val q1 = if (a) { d } else c.toString()
    val q2 = if (a) { d } else c?.trim()
    val q3 = if (a) { d } else c ?: d
    val q4 = if (a) { n } else n + 1
    if (a) { x = 1 } else x = 2
    if (a) x = 1 else x = 2
    // Other shapes are.
    val q5 = if (a) { d } else c as String
    val q6 = if (a) { true } else c is String
    val q7 = if (a) { n } else -n
    val q8 = if (a) { d } else c!!
    val q9 = if (a) { d } else foo()
    val q10 = if (a) { d } else (c ?: d)
    val q11 = if (a) { 1 } else if (n > 1) { 2 } else n.inc()
    val q12 = if (a) 1 else if (n > 1) { 2 } else n.inc()
    val m1 = if (a) {
        d
    } else c.toString()
    val m2 = if (a) {
        d
    } else if (n > 2) {
        d
    } else c ?: d
    val m3 = if (a)
        d
    else c.toString()
}

fun emptyThen(a: Boolean) {
    if (a) else println()
    if (a) ; else println()
    if (a) else { println() }
    if (a) ; else { println() }
    if (a) else if (a) println() else { println() }
    if (a)
    else println()
    if (a)
    else {
        println()
    }
    if (a) {
    } else ;
    if (a) println() else ;
}

fun multiLineByComment(a: Boolean) {
    if (a) /* one
        two */ println() else println()
    if (a) { println() } /* one
        two */ else { println() }
    if (a) println() // trailing comment is outside the if
    if (a) { println() } // trailing comment is outside the if
    if (a) // comment inside
        println()
    val s = if (a) """
        text
    """ else ""
    val t = if (a) { """
        text
    """ } else { "" }
}

fun nesting(a: Boolean, b: Boolean) {
    if (a) b else (if (b) a else { b })
    if (a) { b } else (if (b) { a } else b)
    val x = if (if (a) { b } else a) 1 else { 2 }
    val y = listOf(1).map { if (it > 0) { it } else 0 }
    foo(if (a) 1 else 2, if (b) { 1 } else { 2 })
    if (a) if (b) { println() } else println()
    if (a) { if (b) println() else { println() } } else println()
    if (a) return
    if (a) { return }
    if (a) { println(); println() } else { println() }
    if (a) {
        println()
        println()
    } else {
        println()
    }
    while (a) if (b) { println() } else println()
    for (i in 0..1) if (b) println() else if (a) { println() }
    when {
        a -> if (b) { 1 } else 2
        else -> if (b)
            1
        else {
            2
        }
    }
}

fun labelsAndAnnotations(a: Boolean) {
    if (a) @Suppress("x") { println() } else println()
    if (a) l@ { println() } else println()
    val f = if (a) { -> 1 } else { x -> x }
    val h = if (a) { x, y -> 1 } else { 2 }
    val g = if (a) fun() { } else { }
}

@Suppress("BracesOnIfStatements")
fun suppressed(a: Boolean) {
    if (a) { println() } else println()
}

fun foo(vararg a: Any?): String = ""
