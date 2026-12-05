package c34

class C {
    var p = 0
    fun f() {}
}

fun act(a: () -> Unit) = a()
fun <R> res(a: () -> R): R = a()

fun t1(c: C, flag: Boolean) {
    if (flag) { c.apply { p = 1 } }
}

fun t2(c: C, flag: Boolean) {
    if (flag) { c.apply { p = 1 } } else { c.apply { p = 2 } }
}

fun t3(c: C, n: Int) {
    when (n) { 1 -> { c.apply { p = 1 } } else -> { c.apply { p = 2 } } }
}

fun t4(c: C) {
    try { c.apply { p = 1 } } catch (e: Exception) { c.apply { p = 2 } } finally { c.apply { p = 3 } }
}

fun t5(c: C, flag: Boolean) {
    act { if (flag) { c.apply { p = 1 } } }
    res { if (flag) { c.apply { p = 1 } } else { c } }
    act { try { c.apply { p = 1 } } finally { } }
}

fun t6(c: C, flag: Boolean): Int {
    if (flag) { c.apply { p = 1 } }
    return 1
}

fun t7(c: C, flag: Boolean) = if (flag) { c.apply { p = 1 } } else { c }

fun t8(c: C, flag: Boolean) {
    val x = if (flag) { c.apply { p = 1 } } else if (!flag) { c.apply { p = 2 } } else { c }
    if (flag) { } else if (!flag) { c.apply { p = 3 } } else { c.apply { p = 4 } }
}

fun t9(c: C, n: Int) {
    for (i in 0..n) {
        c.apply { p = 1 }
    }
    do { c.apply { p = 2 } } while (n > 1)
    while (n > 1) { c.apply { p = 3 } }
    repeat(2) { c.apply { p = 4 } }
    repeat(2) { c.apply { p = 5 }; println() }
}
