fun a(x: Int /* after */) {}
fun b(/* before */ x: Int) {}
fun c(x /* before colon */ : Int) {}
fun d(x: /* before type */ Int) {}
fun e(x: Int, /* between */ y: Int) {}
fun f(x: Int /* after comma */, y: Int) {}
fun g(
    x: Int, // after comma eol
    y: Int, // after last comma eol
) {}
fun h(
    x: Int // trailing eol, no comma
) {}
fun i(
    // own line
    x: Int,
    /* own line block */
    y: Int,
) {}
fun j(
    /** doc */
    x: Int,
    /** doc */ y: Int,
    /** doc */
    // eol after doc
    z: Int,
    /** doc one */
    /** doc two */
    w: Int,
    /* block */
    /** doc after block */
    v: Int,
) {}
fun k(
    /** doc */ x: Int = 1 /* trailing default */,
    y: Int = /* in default */ 2,
) {}

class A(
    val x: Int, // eol
    /** doc */
    val y: Int,
    private val z: Int /* block */,
    @Suppress("x") /* after annotation */ val w: Int,
    val v: /* before type */ Int,
)

class B(val x: Int // last, no comma
)

class C(
    /* before */ val x: Int,
    // own line
    val y: Int,
)

val lambda = { x: Int /* c */, y: Int -> x + y }
val lambda2 = { /* c */ x: Int -> x }
val lambda3 = { x: Int, // eol
    y: Int -> x + y }

fun l() {
    try {
    } catch (/* before */ e: Exception) {
    }
    try {
    } catch (e: Exception /* after */) {
    }
    for (/* c */ x in listOf(1)) {}
    for (x /* c */ in listOf(1)) {}
}

fun interface FI {
    fun run(/* c */ x: Int /* d */)
}

val ft: (/* c */ Int, /* d */ x: Int /* e */) -> Unit = { _, _ -> }

class E {
    constructor(x: Int /* c */) {}
    constructor(/** doc */ x: Int, y: Int /* c */, /* d */ z: Int) {}
}

var p: Int = 0
    set(/* c */ value) { field = value }

var q: Int = 0
    set(value /* c */) { field = value }

fun <T> m(x: T /* c */) {}

context(/* c */ a: Int)
fun n() {}
