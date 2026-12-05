package p12

fun foo(): String? = null
fun use(a: Any?) {}
fun cond(): Boolean = true
fun bar(): Int = 1
fun never(): Nothing = throw IllegalStateException()

fun v1(x: Any, c: Collection<Int>) {
    if (x is Boolean) {
        val y = x
        var z = x
        val w = (x)
        use(y); use(z); use(w)
    }
    if (c is MutableList<Int>) {
        var a = c
        val b = c
        var d = b
        use(a); use(b); use(d)
    }
}

class V2(val p: Any) {
    fun m() {
        if (p is Boolean) {
            val q = p
            val r = this.p
            use(q); use(r)
        }
    }
}

fun v3(x: Any?) {
    val y = x as Boolean
    val z = x
    var m = mutableListOf(1)
    val n = x!!
    use(y); use(z); use(m); use(n)
}

fun t26() {
    var v: String? = foo()
    v = "a"
    try {
        v = foo()
        if (v == null) v = "b"
    } catch (e: Exception) { v!! }
}

fun t27() {
    var v: String? = foo()
    v = "a"
    try {
        v = null
        bar()
        v = "b"
    } catch (e: Exception) { v!! }
}

fun t28() {
    var v: String? = foo()
    v = "a"
    try {
        v = null
        bar()
        v = "b"
    } finally { v!! }
}

fun t29(x: String?) {
    try {
        if (x == null) return
    } finally { x!! }
}

fun t30() {
    var v: String? = foo()
    v = "a"
    try {
        v = foo()
        return
    } finally { v!! }
}

fun t31() {
    var v: String? = foo()
    v = "a"
    try {
        v = foo()
        if (cond()) return
        v = "b"
    } catch (e: Exception) { v!! }
}

fun c1(x: String?) {
    class L {
        val c = x!!
        val d = x!!
        init { x!! }
    }
}

fun c2(x: String?) {
    val o = object {
        val c = x!!
        val d = x!!
        init { x!! }
    }
    x!!
    use(o)
}

fun c3(x: String?) {
    val o = object {
        init { if (x == null) throw IllegalStateException() }
        val d = x!!
        fun m() { x!! }
    }
    use(o)
}

class C4(val p: String?) {
    init { if (p == null) throw IllegalStateException() }
    val d = p!!
    init { p!! }
    fun m() { p!! }
}

fun n1(x: String?) {
    if (x != null) {
        if (x == null) {
            use(x)
            bar()
        }
    }
}

fun n2(x: String?) {
    if (x != null) {
        if (x == null) {
            x?.length
            x ?: bar()
        }
        bar()
    }
}

fun n3(x: Any) {
    if (x is String) {
        if (x !is String) {
            use(x)
            bar()
        }
    }
}

fun u1(x: String?, y: String?) {
    val z = x ?: y ?: return
    x!!
}

fun u2(x: String?, y: String?) {
    val z = x ?: y
    if (z != null) x!!
}

fun u3(x: String?) {
    val b = x.isNullOrEmpty()
    if (!b) x!!
}

fun u4(x: String?) {
    val b = !x.isNullOrBlank()
    if (b) x!!
}

fun u5(x: String?) {
    if (!x.isNullOrEmpty() && cond()) x!!
}

fun u6(x: String?, y: String?) {
    if (x.isNullOrEmpty() || y.isNullOrEmpty()) return
    x!!
    y!!
}

fun u7(x: Any?) {
    val s = x as? String ?: return
    x!!
    s!!
}

fun u8(x: Any?) {
    val s = x as? String
    s ?: return
    x!!
}

fun u9(x: String?) {
    val n = x?.length ?: 0
    if (n > 0) x!!
}

fun u10(x: String?) {
    val len = x?.length
    if (len == null) return
    x!!
}

fun u11(x: String?) {
    val ok = x != null && x.isNotEmpty()
    if (ok) x!!
    if (!ok) x!!
}

fun u12(x: String?) {
    val bad = x == null || x.isEmpty()
    if (bad) x!!
    if (!bad) x!!
}
