package fixture

val a = 1
// comment
val b = 2

val c = 3

// comment after blank
val d = 4
/** doc */
fun e() {}
fun f() {}
/* block */
fun g() {}
val h = 1 // trailing
val i = 2

// blank line with spaces
val j = 3

/** doc */
class K {
    val first = 1
    // comment
    val second = 2
    fun third() {}
    /**
     * Doc.
     */
    fun fourth() {}
    init {}
    // before init
    init {}
}

// before an enum
enum class E {
    ONE,
    // two
    TWO,

    // three
    THREE,
}

fun local() {
    val a = 1
    // comment
    val b = 2
    println(a)
    // comment
    val c = 3
}

typealias T1 = String
// alias
typealias T2 = String
