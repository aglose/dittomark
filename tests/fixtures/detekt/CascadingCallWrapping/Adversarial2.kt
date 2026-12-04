// Adversarial cases, second round: comments between the links, prefix operators under an
// elvis, annotations and labels on the selector.
package adversarial2

annotation class Ann

class N {
    val n: N get() = this
    val q: N? get() = this
    fun f(): N = this
    operator fun unaryMinus(): N = this
    operator fun not(): N = this
}

fun comments(c: N, d: N?) {
    c /** doc */ .f().f()
    c /* a
    */.f().f()
    c // line
        .f() /** doc */ .f()
    c
        .f() /* block */ .f()
    c
        .f() /* multi
        line */ .f()
    c
        .f() // line
        .f()
    c.f() /** doc
    */.f().f()
}

fun prefixes(c: N, d: N?) {
    val a1 = -c
        .f() ?: c
    val a2 = !c
        .f() ?: c
    val a3 = -!c
        .f() ?: c
    val a4 = -c
        .f()
        .f() ?: c
    val a5 = (-c
        .f()).f()
    val a6 = -(c
        .f()).f()
    val a7 = l@ c
        .f() ?: c
    val a8 = @Ann c
        .f() ?: c
    val a9 = d
        ?.q?.n ?: c
}

fun suppressed(c: N) {
    @Suppress("CascadingCallWrapping")
    c
        .f().f()
    val x = @Suppress("CascadingCallWrapping") c
        .f().f()
    c
        .f().let @Suppress("CascadingCallWrapping") { it }
}
