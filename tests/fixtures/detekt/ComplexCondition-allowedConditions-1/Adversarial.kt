fun f(x: Any, a: Boolean, b: Boolean, c: Boolean) {
    when (x) {
        is String if (a && b) -> println()
        is Int if a || b -> println()
        else -> {}
    }
    if (/* c */ a && b) {}
    if (
        // c
        a || b
    ) {}
    if (@Suppress("x") (a && b)) {}
    if (l@ (a && b)) {}
    while ((a) && b) {}
    do {} while (a || run { b && c })
    do while (a && b)
    if (a == (b && c)) {}
    if (a ?: b || c) {}
    if (listOf(a && b).isEmpty()) {}
    if (if (a && b) c else a || b) {}
    if (fun() = a && b) {}
    val y = if (a and b) 1 else 2
    if (object { val p = a && b }.p) {}
    if ("${a && b}" == "") {}
}
class K(val a: Boolean = if (true && false) true else false) {
    init { while (a && a) {} }
    val p get() = if (a || a) 1 else 2
}
