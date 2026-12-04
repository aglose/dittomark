// Adversarial cases: comments, modifiers and annotations before a local destructuring
// declaration, and the declaration in every position.
package adversarial

data class Six(val a: Int, val b: Int, val c: Int, val d: Int, val e: Int, val f: Int)
annotation class Ann

fun comments(p: Six) {
    /** doc */ // plain after doc
    val (a, b, c, d, e, f) = p
    // plain
    /** doc after plain */
    val (a1, b1, c1, d1, e1, f1) = p
    /** a */ /** b */ val (a2, b2, c2, d2, e2, f2) = p
    /** doc */ @Ann val (a3, b3, c3, d3, e3, f3) = p
    @Ann /** doc inside */ val (a4, b4, c4, d4, e4, f4) = p
    /** doc */ @Suppress("unused") var (a5, b5, c5, d5, e5, f5) = p
    run { /** doc */ val (a6, b6, c6, d6, e6, f6) = p }
    listOf(p).forEach { /** doc */ (a7, b7, c7, d7, e7, f7) -> println(a7) }
    for (/** doc */ (a8, b8, c8, d8, e8, f8) in listOf(p)) println(a8)
    val x = 1; /** doc */ val (a9, b9, c9, d9, e9, f9) = p
}

fun positions(p: Six) {
    val o = object {
        init { val (a, b, c, d, e, f) = p }
        fun m() { val (a, b, c, d, e, f) = p }
        val q = run { val (a, b, c, d, e, f) = p; a }
    }
    class Local {
        init { val (a, b, c, d, e, f) = p }
        val g get() = run { val (a, b, c, d, e, f) = p; a }
        companion object { fun h(p: Six) { val (a, b, c, d, e, f) = p } }
    }
    fun local(x: Six = run { val (a, b, c, d, e, f) = p; p }) = x
    val s = "${run { val (a, b, c, d, e, f) = p; a }}"
    if (true) { val (a, b, c, d, e, f) = p }
    when { else -> { val (a, b, c, d, e, f) = p } }
    try { val (a, b, c, d, e, f) = p } catch (t: Throwable) { val (a, b, c, d, e, f) = p } finally { val (a, b, c, d, e, f) = p }
    val (a, b, c, d, e, f) = p; val (g, h, i, j, k, l) = p
    listOf(p).map { (a, b, c, d, e, f) -> a }.map { (it to it) }
    val fn: (Six) -> Int = { (a, b, c, d, e, f): Six -> a }
    val anon = fun(s: Six): Int { val (a, b, c, d, e, f) = s; return a }
}

class Member {
    init { val (a, b, c, d, e, f) = Six(1, 2, 3, 4, 5, 6) }
    val prop = Six(1, 2, 3, 4, 5, 6).let { (a, b, c, d, e, f) -> a }
}

enum class En {
    A { init { val (a, b, c, d, e, f) = Six(1, 2, 3, 4, 5, 6) } }
}
