// Adversarial cases: what the outer branch may be, and where the outer `if` may stand.
package adversarial

annotation class Ann

fun branches(a: Boolean, b: Boolean, x: Int) {
    if (a) when (if (b) 1) { else -> 0 }
    if (a) when (if (b) 1 else 2) { else -> 0 }
    if (a) when (val y = if (b) 1) { else -> 0 }
    if (a) throw if (b) Exception() else Exception()
    if (a) @Ann if (b) println()
    if (a) { @Ann if (b) println() }
    if (a) { /** doc */ if (b) println() }
    if (a) { if (b) println(); }
    if (a) { ; if (b) println() }
    if (a) { if (b) println() /** trailing doc */ }
    if (a) { l@ if (b) println() }
    if (a) { (if (b) println()) }
    if (a) { if (b) println() } else ;
    if (a) { if (b) println() else ; }
    if (a) { if (b) { if (x > 0) println() } }
    if (a) { if (b) println() }.let { }
    if (a) { if (b) println() } ?: Unit
    if (a) { fun g() {} }
    if (a) { class C; if (b) println() }
    if (a) { if (b) println() }; if (a) { if (b) println() }
    if (a) { -if (b) 1 else 2 }
    if (a) { if (b) 1 }!!
    if (a) { if (b) 1 } as Any
    if (a) { if (b) 1 } is Any
    if (a) { !if (b) true }
    if (a) { x.let { if (b) println() } }
    if (a) { { if (b) println() } }
    if (a) { object { init { if (b) println() } } }
    if (a) { return if (b) println() }
    if (a) { throw if (b) Exception() else Exception() }
    if (a) return@branches if (b) Unit
    if (a) { typealias T = Int }
}

fun positions(a: Boolean, b: Boolean) {
    val y = if (a) { if (b) 1 }
    fun g() = if (a) { if (b) println() }
    run { if (a) { if (b) println() } }
    when { a -> if (b) { if (a) println() } else -> {} }
    when (a) { true -> if (b) { if (a) println() }; else -> {} }
    do if (a) { if (b) println() } while (false)
    for (i in 0..1) if (a) { if (b) println() }
    while (false) if (a) { if (b) println() }
    val s = "${if (a) { if (b) 1 }}"
    listOf(if (a) { if (b) 1 })
    try { if (a) { if (b) println() } } finally { if (a) { if (b) println() } }
    if (if (a) { if (b) true } == Unit) println()
    if (a) { if (b) println() } else if (b) { if (a) println() }
    if (a) println() else { if (b) { if (a) println() } }
}

class InClass(val a: Boolean, val b: Boolean) {
    init { if (a) { if (b) println() } }
    val p get() = if (a) { if (b) 1 }
    fun d(x: Any? = if (a) { if (b) 1 }) = x
    companion object { fun c(a: Boolean, b: Boolean) { if (a) { if (b) println() } } }
}

@Suppress("CollapsibleIfStatements")
fun suppressed(a: Boolean, b: Boolean) { if (a) { if (b) println() } }
