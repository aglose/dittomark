// Cases beyond the Spec: branches that are not blocks, where the outer `if` may stand, what
// else may be in the block.

fun notBlocks(a: Boolean, b: Boolean): Int {
    // An `if` directly as the branch has no expression children: not reported.
    if (a) if (b) println()
    // These branches have the inner `if` as their only expression child: reported.
    if (a) (if (b) println())
    if (a) ((if (b) println()))
    if (a) l@ if (b) println()
    if (a) @Suppress("x") if (b) println()
    if (a) return if (b) 1 else 2
    if (a) return if (b) 1
    if (a) throw if (b) IllegalStateException()
    if (a) return@notBlocks if (b) 1
    if (a) fun() = if (b) 1
    // These have other expression children: not reported.
    if (a) !if (b) true else false
    if (a) println(if (b) 1)
    if (a) run { if (b) println() }
    if (a) (if (b) 1 else 2)
    if (a) { -> if (b) println() }
    if (a) when { else -> if (b) println() }
    return 0
}

fun positions(a: Boolean, b: Boolean, list: List<Int>) {
    // Bodies of loops, `if`s and `else`s are not places for the outer `if`.
    for (i in list) if (a) { if (b) println() }
    while (a) if (a) { if (b) println() }
    do if (a) { if (b) println() } while (a)
    if (a) println() else if (a) { if (b) println() }
    if (a) if (a) { if (b) println() }
    // Blocks, lambdas, `when` branches, initializers, arguments and conditions are.
    for (i in list) { if (a) { if (b) println() } }
    while (a) { if (a) { if (b) println() } }
    list.forEach { if (a) { if (b) println() } }
    when {
        b -> { if (a) { if (b) println() } }
        a -> if (a) { if (b) println() }
    }
    when {
        a -> if (a) { if (b) println() } else println()
        else -> if (a) { if (b) println() }
    }
    val x = if (a) { if (b) 1 }
    println(if (a) { if (b) 1 })
    if (if (a) { if (b) true } == Unit) println()
    if (a) { println() } else { if (a) { if (b) println() } }
    try { if (a) { if (b) println() } } finally { if (a) { if (b) println() } }
    val f = fun() { if (a) { if (b) println() } }
    (if (a) { if (b) println() })
}

fun fun1(a: Boolean, b: Boolean) = if (a) { if (b) println() }

val property get() = if (true) { if (false) println() }

fun blockContents(a: Boolean, b: Boolean) {
    // Comments and semicolons are not statements.
    if (a) {
        // before
        if (b) println()
        /* after */
    }
    if (a) { if (b) println(); }
    if (a) { ; if (b) println() }
    // Anything else is.
    if (a) {
        val x = 1
        if (b) println(x)
    }
    if (a) {
        if (b) println()
        if (b) println()
    }
    if (a) { }
    if (a) { println() }
    if (a) { l@ if (b) println() }
    if (a) { (if (b) println()) }
    // An empty `else` is no `else`.
    if (a) { if (b) println() } else ;
    if (a) { if (b) println() else ; }
    if (a) { if (b) println() else { } }
    if (a) { if (b) println() } else { }
    // Three levels: the two outer ones are reported.
    if (a) {
        if (b) {
            if (a) {
                println()
            }
        }
    }
    // With an `else if` chain inside or outside.
    if (a) {
        if (b) println() else if (a) println()
    }
    if (a) {
        if (b) { if (a) println() }
    } else if (b) {
        if (a) { if (b) println() }
    }
}

@Suppress("CollapsibleIfStatements")
fun suppressed(a: Boolean, b: Boolean) {
    if (a) { if (b) println() }
}
