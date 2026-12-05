fun f(a: Boolean, b: Boolean, c: Boolean, d: Boolean, x: Int, y: Int) {
    if (a && b) {}
    if (a || b) {}
    if (a && b && c) {}
    if (a || b || c) {}
    if (a && b || c) {}
    if (a || b && c) {}
    if (a && b || c && d) {}
    if (a || b && c || d) {}
    if ((a && b) || c) {}
    if (a && (b || c)) {}
    if (a && b || (c && d)) {}
    if (a && (b || c && d)) {}
    if (a == b && c || d) {}
    if (x > 1 && y < 2 || x == y) {}
    if (!a && b || c) {}
    if (a && !(b || c)) {}
    if (a && b || c == (d && a)) {}
    val v = a && b || c
    val w = (a && b) || c
    val z = a ?: b && c || d
    val q = a && b ?: c || d
    foo(a && b || c, d)
    foo(a && b, c || d)
    foo(a && foo(b || c))
    foo { a && b || c }
    while (a || b && c) {}
    val s = x infix y && a || b
    val t = a && b || c || d && a
    return a || b && c
}

fun g(a: Boolean, b: Boolean, c: Boolean) = a && b ||
    c

fun h(a: Boolean, b: Boolean, c: Boolean) =
    a ||
        b &&
        c

val top = true && false || true
