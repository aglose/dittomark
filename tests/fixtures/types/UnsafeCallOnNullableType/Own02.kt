package p2

fun bar(): Int = 1
fun foo(a: Int, b: Int): Int = a + b
fun never(): Nothing = throw IllegalStateException()
val neverProp: Nothing get() = throw IllegalStateException()

fun g1(): Int {
    return foo(return 1, bar())
}

fun g2(): Int {
    foo(bar(), return 1)
    return 2
}

fun g3(c: Boolean): Int {
    if (c) return 1 else throw IllegalStateException()
    val a = 1
    return a
}

fun g4(c: Boolean): Int {
    when (c) {
        true -> return 1
        false -> return 2
    }
    return 3
}

fun g5(): Int {
    while (true) {
        bar()
    }
    return 3
}

fun g6(c: Boolean): Int {
    while (true) {
        if (c) break
    }
    return 3
}

fun g7(): Int {
    do {
        bar()
    } while (true)
    return 3
}

fun g8(): Int {
    try {
        return 1
    } finally {
        bar()
    }
    return 2
}

fun g9(): Int {
    try {
        return 1
    } catch (e: Exception) {
        bar()
    }
    return 2
}

fun g10(): Int {
    never()
    return 2
}

fun g11(): Int {
    neverProp
    return 2
}

fun g12() {
    return
    fun local() {}
    class X
    val o = object {}
    var v = 1
    v = 2
    v++
    "str"
    val l = { 1 }
    if (v > 1) {
        bar()
    } else {
        bar()
    }
    for (i in 1..2) {
        bar()
    }
}

fun g13(c: Boolean) {
    if (c) {
        return
        bar()
    }
    bar()
}

fun g14(): Int {
    run { return 1 }
    return 2
}

fun g15(l: List<Int>): Int {
    l.forEach { return 1 }
    return 2
}

fun g16(): Int {
    run {
        return 1
        bar()
    }
}

fun g17(): Int {
    foo(never(), bar())
    return 1
}

fun g18(): Int {
    val x: Int = throw IllegalStateException()
    return x
}

fun g19(): Int {
    return return 1
}

fun g20(): String {
    val s = "a${return "x"}b"
    return s
}

fun g21(): Int {
    null!!
    return 1
}

fun g22(c: Boolean): Int {
    if (c && return 1) {
        bar()
    }
    return 2
}

fun g23(c: Boolean): Int {
    c || throw IllegalStateException()
    return 2
}

fun g24(s: String?): Int {
    s?.let { return 1 }
    return 2
}

fun g25(s: String): Int {
    s.let { return 1 }
    return 2
}

fun g26(s: String): Int {
    val x = s ?: run {
        bar()
        "a"
    }
    return x.length
}

fun g27(): Int {
    val x = bar() + (return 1)
    return x
}

fun g28(): Int {
    val x = foo(1, never())
    return x
}

fun g29(c: Boolean): Int {
    val x = if (c) never() else return 1
    return x
}

fun g30(): Int {
    throw IllegalStateException(never())
}

fun g31(): Int {
    return 1
    // comment
    @Suppress("unused") val z = 1
}

fun g32(): Int {
    (return 1)
    bar()
}

fun g33(l: List<Int>): Int {
    for (i in l) {
        if (i > 1) continue else break
        bar()
    }
    return 1
}

fun g34(): Int {
    lbl@ while (true) {
        while (true) {
            break@lbl
        }
        bar()
    }
    return 1
}

class C1 {
    val p: Int = never()
    val q: Int = 1
    init {
        never()
        bar()
    }
    val r: Int = 2
}

val top: Int get() {
    return 1
    bar()
}

fun g35(): Int = never().let { 1 }

fun g36(): Int {
    never().toString()
    return 1
}
