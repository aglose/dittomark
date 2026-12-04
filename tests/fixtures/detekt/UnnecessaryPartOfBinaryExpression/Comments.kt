package cases

fun comments(a: Boolean, b: Boolean) {
    val c1 = a || // trailing
        a
    val c2 = a ||
        /* leading */ a
    val c3 = a /* x */ || b || a /* y */
    val c4 = foo(1 /* one */, 2) || foo(1, 2)
    val c5 = a ||
        // a line comment
        a
    val c6 = (a /* in */) || (a)
    val c7 = a || a
    val c8 = x.y() || x
        .y()
    val c9 = x.y() || x // c
        .y()
}
