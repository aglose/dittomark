package fixture

fun cases(a: Boolean, b: Boolean, c: Boolean): Int {
    val x1 = if (a) 1 else 2
    val x2 = if (a)
        1
    else
        2
    val x3 = if (a) 1
    else 2
    val x4 = if (a) {
        1
    } else 2
    val x5 = if (a) 1 else {
        2
    }
    val x6 = if (a) 1 else if (b) 2 else 3
    val x7 = if (a) {
        1
    } else if (b) 2 else 3
    val x8 = if (a) {
        1
    } else if (b) {
        2
    } else {
        3
    } ?: 4
    val x9 = if (a) {
        "1"
    } else if (b) {
        "2"
    } else {
        "3"
    }.plus("4")
    val x10 = if (a) // comment
        1 else 2
    val x11 = if (a) /* c */ 1 else /* d */ 2
    val x12 = if (a) if (b) 1 else 2 else 3
    val x13 = if (a)
        if (b) 1 else 2
    else 3
    val x15 = if (a) """
        raw
    """ else "y"
    val x16 = if (a) listOf(
        1,
    ) else listOf()
    if (a) return 1
    if (a)
        return 2
    if (a) foo() else if (b) bar() else
        baz()
    val x17 = if (a) 1 else if (b) {
        2
    } else 3
    val x18 = if (a) { 1 } else if (b) 2 else 3
    return if (a) @Suppress("x") 1 else 2
}

fun foo() = 1

fun bar() = 2

fun baz() = 3
