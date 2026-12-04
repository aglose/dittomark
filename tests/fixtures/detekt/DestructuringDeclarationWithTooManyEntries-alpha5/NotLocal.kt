// A destructuring declaration outside a function is a syntax error. The Kotlin parser keeps its
// entries inside the error element, so detekt counts none and reports nothing.

// plain
val (a, b, c, d, e, f) = six

/** doc */
val (a1, b1, c1, d1, e1, f1) = six

class Holder {
    // plain
    val (a, b, c, d, e, f) = six

    /** doc */
    val (a1, b1, c1, d1, e1, f1) = six

    fun local() {
        val (a2, b2, c2, d2, e2, f2) = six
    }
}

object Single {
    val (a, b, c, d, e, f) = six
    val lambda = { (a3, b3, c3, d3, e3, f3): Six -> a3 }
}
