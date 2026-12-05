package p7

fun foo(): String? = null
fun use(a: Any?) {}
fun cond(): Boolean = true
fun bar(): Int = 1
fun never(): Nothing = throw IllegalStateException()

fun d1(x: String?) {
    var v = x
    if (v != null) x!!
}

fun d2(x: String?) {
    var v = x
    if (x != null) v!!
}

fun d3(x: String?) {
    var v: String? = null
    v = x
    if (v != null) x!!
}

fun d4(x: String?) {
    var v: String? = null
    v = x
    if (x != null) v!!
}

fun d5(x: String?) {
    var ok = x != null
    if (ok) x!!
}

fun d6(x: String?) {
    var ok = false
    ok = x != null
    if (ok) x!!
}

fun d7(x: String?) {
    val ok: Boolean = x != null
    if (ok) x!!
}

fun d8(p: String?) {
    var x = p
    val ok = x != null
    x = foo()
    if (ok) x!!
}

fun d9(p: String?) {
    var x = p
    val y = x
    x = foo()
    if (y != null) x!!
    if (x != null) y!!
}

fun d10(p: String?) {
    var x = p
    val y = x
    if (y != null) {
        x = foo()
        y!!
        x!!
    }
}

fun d11(x: String?): Int {
    x.also { return 1 }
    return 2
}

fun d12(x: String?) {
    do {
        if (x == null) continue
        x!!
    } while (x == null)
    x!!
}

fun d13(x: String?) {
    do {
        bar()
    } while (x == null)
    x!!
}

fun d14(x: String?, l: List<String?>) {
    for (e in l) {
        if (e == null) continue
        e!!
        if (x == null) break
    }
    x!!
}

fun d15(x: String?) {
    class L {
        init {
            x!!
        }
    }
    x!!
}

fun d16(x: String?) {
    val o = object {
        init {
            x!!
        }
    }
    x!!
}

fun d17(x: String?) {
    val o = object {
        val q = x!!
    }
    x!!
}

fun d18() {
    var s: String? = foo()
    s += "a"
    s!!
}

fun d19() {
    var n: Int? = 1
    n = n?.plus(1)
    n!!
}

fun d20(x: Any?) {
    if (x!! is String) use(x.length)
}

fun d21(x: String?) {
    val y = x!!
    y!!
}

fun d22(x: Any?) {
    val y = x as String
    val z = x
    use(z.length)
}

fun d23(x: String?, y: String?) {
    val both = x != null && y != null
    if (both) { x!!; y!! }
    val either = x != null || y != null
    if (either) x!!
    if (!either) x!!
}

fun d24(x: String?) {
    val isNull = x == null
    if (!isNull) x!!
    if (isNull) return
    x!!
}

fun d25(x: String?) {
    val n = x?.length
    val m = n
    if (m != null) x!!
}

fun d26(x: String?) {
    val r = if (cond()) x != null else false
    if (r) x!!
}

fun d27(x: String?) {
    if (if (cond()) x != null else false) x!!
}

fun d28(x: String?) {
    val r = when { cond() -> x != null; else -> false }
    if (r) x!!
}

fun d29(x: String?) {
    val r = run { x != null }
    if (r) x!!
}

fun d30(x: String?) {
    val r = (x != null).also { use(it) }
    if (r) x!!
}

fun d31(x: String?) {
    val r = x ?: foo()
    if (r != null) x!!
}

fun d32(x: String?) {
    val a = x?.length ?: return
    x!!
}

fun d33(x: String?) {
    if ((x ?: return).isEmpty()) x!!
    x!!
}

fun d34(x: String?): Boolean {
    return x != null && x!!.isEmpty()
}

fun d35(x: String?, y: String?) {
    if (x == null && y == null) return
    x!!
}

fun d36(x: String?, y: String?) {
    if (x == null || y == null) return
    x!!
    y!!
}

fun d37(x: String?) {
    while (true) {
        if (x != null) break
    }
    x!!
}

fun d38(x: String?) {
    while (x == null) {
        if (cond()) break
    }
    x!!
}

fun d39(x: String?) {
    val f = x
    f ?: return
    x!!
}

fun d40(x: String?) {
    x?.let { return }
    x!!
    bar()
}

fun d41(x: String?) {
    if (x == null) {
        x!!
        bar()
    }
}

fun d42(): Int {
    val x: String? = null
    x!!
    return bar()
}

fun d43(): Int {
    val x = null
    x!!
    return bar()
}
