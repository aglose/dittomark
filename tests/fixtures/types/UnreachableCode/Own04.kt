package p4

fun foo(): String? = null
fun use(a: Any?) {}
fun cond(): Boolean = true

fun a1(x: String?) {
    if (x != null) x!! else x!!
}

fun a2(x: String?) {
    if (x == null) return
    x!!
}

fun a3(x: String?) {
    x ?: return
    x!!
}

fun a4(x: Any?) {
    x as String
    x!!
}

fun a5(x: String?) {
    x?.length ?: return
    x!!
}

fun a6(x: Any?) {
    if (x is String) x!!
    if (x !is String) return
    x!!
}

fun a7(x: String?) {
    var y = x
    while (y == null) {
        y = foo()
    }
    y!!
}

fun a8(x: String?) {
    if (x != null && x.length > 0) x!!
    if (x == null || x.isEmpty()) return
    x!!
}

fun a9(x: String?) {
    val ok = x != null
    if (ok) x!!
}

fun a10(x: String?) {
    val y = x
    if (y != null) x!!
    if (x != null) y!!
}

fun a11() {
    var v: String? = foo()
    if (v != null) {
        v!!
        v = null
        v!!
    }
    v = "a"
    v!!
    v = foo()
    v!!
}

fun a12(p: String) {
    var v: String? = "a"
    v!!
    val w: String? = "a"
    w!!
    val u: String? = p
    u!!
    val t: Any = p
    use(t.length)
    var s: String? = p
    s!!
    var r: String? = null
    r!!
    var q: Any? = p
    use(q.length)
    q!!
}

fun a13() {
    var v: String? = foo()
    if (v != null) {
        run { v!! }
        val f = { v!! }
        use(f)
    }
}

fun a14() {
    var v: String? = foo()
    if (v != null) {
        val f = { v!! }
        use(f)
        v = null
    }
}

fun a15() {
    var v: String? = foo()
    val f = { v = null }
    if (v != null) {
        v!!
    }
    use(f)
}

fun a16(c: Boolean) {
    var v: String? = "a"
    while (cond()) {
        v!!
        v = null
    }
    v!!
    var w: String? = "a"
    while (cond()) {
        w!!
    }
    w!!
}

fun a17(x: String?) {
    when (x) {
        null -> x!!
        else -> x!!
    }
    when {
        x == null -> x!!
        else -> x!!
    }
}

fun a18(x: Any?) {
    when (x) {
        is String -> x!!
        is Int? -> x!!
        else -> x!!
    }
    when (val y = x) {
        null -> {}
        else -> {
            y!!
            x!!
        }
    }
}

fun a19() {
    var v: String? = null
    try {
        v = "a"
        v!!
    } catch (e: Exception) {
        v!!
    } finally {
        v!!
    }
    v!!
}

fun a20(x: String?) {
    x?.let { x!! }
    x?.let { it!! }
    x?.also { use(it); x!! }
    x!!
}

fun a21(x: String?, y: String?, z: String?, w: String?, u: String?) {
    require(x != null)
    x!!
    requireNotNull(y)
    y!!
    checkNotNull(z)
    z!!
    check(w != null)
    w!!
    if (u.isNullOrEmpty()) return
    u!!
}

fun a22(x: String?, y: String, z: String?) {
    if (x == "a") x!!
    if (x == y) x!!
    if (x === y) x!!
    if (x == z) x!!
    if (x != y) return
    x!!
}

fun a23(x: String?) {
    if ((x != null) == true) x!!
    if (!(x == null)) x!!
    if ((x != null)) x!!
    if (x != null == false) return
    x!!
}

fun a24(b: Boolean?) {
    if (b == true) b!!
    if (b ?: false) b!!
    if (b != false) b!!
}

fun <T> a25(t: T, u: T?) {
    t!!
    u!!
    t?.toString()
    if (t != null) {
        t!!
        t?.toString()
    }
}

fun <T : Any> a26(t: T, u: T?) {
    t!!
    u!!
    t?.toString()
}

fun a27() {
    System.getProperty("x")!!
    System.getProperty("x")?.length
    val p = System.getProperty("x")
    p!!
    p?.length
    if (p != null) {
        p!!
        p?.length
    }
    val f = java.io.File("x")
    f.parentFile?.name
    f.parentFile!!
}

fun a28(x: String?) {
    val a = x ?: foo() ?: return
    a!!
    x!!
}

fun a29(x: String?) {
    val n = x?.length
    if (n != null) x!!
    val m = x!!.length
    m!!
}

fun a30(x: String?): Int {
    return x!!.length + x!!.length
}
