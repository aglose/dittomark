package fixture

fun cases(a: Boolean, b: Boolean, c: Int?): Int {
    val x1 = if (a) 1 else 2
    val x2 = if (a) { 1 } else 2
    val x3 = if (a) 1 else { 2 }
    val x4 = if (a) { 1 } else { 2 }
    val x5 = if (a) 1 else if (b) { 2 } else 3
    val x6 = if (a) { 1 } else if (b) 2 else 3
    val x7 = if (a) 1 else if (b) 2 else 3
    val x8 = if (a) {
        1
    } else if (b) {
        2
    } else {
        3
    }
    val x9 = if (a) if (b) { 1 } else 2 else 3
    val x10 = if (a) 1 else if (b) 2 else { 3 }
    val x11 = if (a) c ?: 1 else { 2 }
    val x12 = if (a) if (b) { 1 } else { 2 } ?: 3 else 4
    val x14 = if (a) -1 else { 2 }
    val x15 = if (a) run { 1 } else { 2 }
    val x16 = if (a) (if (b) { 1 } else { 2 }) else 3
    val x17 = if (a) /* c */ 1 else { 2 }
    val x18 = if (a) { 1 } else /* c */ 2
    val x19 = if (a) when (c) { else -> 1 } else { 2 }
    val x20 = if (a) { 1 } else try { 2 } catch (e: Exception) { 3 }
    if (a) return 1
    if (a) { return 1 }
    val x21 = if (a) { 1 } else if (b) if (a) 2 else 3 else 4
    return if (a) { 1 } else @Suppress("x") 2
}
