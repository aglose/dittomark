package c28

class C {
    var p = 0
    fun f() {}
}

fun act(a: () -> Unit) = a()

fun test(c: C, flag: Boolean, n: Int): Int {
    c.apply { p = 1 }
    if (flag) { c.apply { p = 2 } }
    if (flag) c.apply { p = 3 }
    if (flag) { c.apply { p = 4 } } else { c.apply { p = 5 } }
    for (i in 0..n) c.apply { p = 6 }
    for (i in 0..n) { c.apply { p = 7 } }
    while (n > 100) { c.apply { p = 8 } }
    when (n) { 1 -> c.apply { p = 9 }; else -> { c.apply { p = 10 } } }
    try { c.apply { p = 11 } } catch (e: Exception) { c.apply { p = 12 } } finally { c.apply { p = 13 } }
    act { c.apply { p = 14 } }
    act { c.apply { p = 15 }; println() }
    run { c.apply { p = 16 } }
    run { c.apply { p = 17 }; println() }
    listOf(1).forEach { c.apply { p = 18 } }
    listOf(1).map { c.apply { p = 19 } }
    val v = if (flag) { c.apply { p = 20 } } else { c }
    val w = when (n) { 1 -> { c.apply { p = 21 } } else -> c }
    val x = try { c.apply { p = 22 } } finally { }
    val lam = { c.apply { p = 23 } }
    val lam2: () -> Unit = { c.apply { p = 24 } }
    val y = c.apply { p = 25 }
    println(c.apply { p = 26 })
    c.apply { p = 27 }.f()
    c.apply { p = 28 }?.f()
    c.apply { p = 29 } ?: c
    c.apply { p = 30 }
    return c.apply { p = 31 }.p
}
