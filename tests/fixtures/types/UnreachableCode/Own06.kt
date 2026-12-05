package p6

fun foo(): String? = null
fun use(a: Any?) {}
fun cond(): Boolean = true
fun bar(): Int = 1
fun never(): Nothing = throw IllegalStateException()

enum class E { A, B }
sealed class S { object X : S(); class Y : S() }

class K1 {
    constructor(a: Int) {
        return
        bar()
    }
    val o = object : Runnable {
        override fun run() {
            return
            bar()
        }
    }
    val l by lazy {
        never()
        bar()
    }
    var p: Int = 1
        set(value) {
            return
            bar()
        }
}

enum class E2 {
    A {
        override fun f() {
            return
            bar()
        }
    };
    open fun f() {}
}

fun c1() {
    fun local() {
        return
        bar()
    }
    class L {
        init {
            never()
            bar()
        }
        fun m() {
            return
            bar()
        }
        val q = run {
            never()
            bar()
        }
    }
    val o = object {
        init {
            never()
            bar()
        }
        val z = run {
            never()
            bar()
        }
    }
    use(o)
    local()
}

fun c2(f: () -> Unit = { never(); bar() }) {}

fun c3(x: String?, s: String) {
    if (x != null) {
        x ?: "a"
    }
    s?.length ?: 0
    (s?.length)!!
    val y: String? = x
    if (x != null) y!!
}

fun c4(x: String?) {
    val y: String? = x
    if (y != null) x!!
}

fun c5(x: Any?) {
    x as String?
    use(x.length)
    x!!
}

fun c6(x: Any?) {
    if (x as? String != null) use(x.length)
    val z = x as? String ?: return
    use(x.length)
    x!!
}

fun c7(x: String?) {
    try {
        x!!
    } finally {
        bar()
    }
    x!!
}

fun c8(x: String?) {
    try {
        x!!
    } catch (e: Exception) {
        return
    }
    x!!
}

fun c9(x: String?) {
    try {
        bar()
    } catch (e: Exception) {
        x!!
    } finally {
        bar()
    }
    x!!
}

fun c10(x: String?) {
    if (x != null) {
        fun local() { x!! }
        val o = object { fun m() { x!! } }
        class L { fun m() { x!! } }
        local(); use(o); use(L())
    }
}

fun c11(x: Any?, y: String, z: Any) {
    if (x == y) use(x.length)
    if (x === y) use(x.length)
    if (z == y) use(z.length)
    if (z === y) use(z.length)
}

fun c12(e: E, b: Boolean, s: S, n: E?): Int {
    when (e) {
        E.A -> return 1
        E.B -> return 2
    }
    bar()
}

fun c13(s: S): Int {
    when (s) {
        is S.X -> return 1
        is S.Y -> return 2
    }
    bar()
}

fun c14(e: E): Int {
    when (e) {
        E.A -> return 1
        else -> return 2
    }
    bar()
}

fun c16(x: String?) {
    var v = x
    while (cond()) {
        if (v != null) {
            v!!
        }
        v = foo()
    }
}

fun c17(x: String?) {
    var v = x
    if (v != null) {
        while (cond()) {
            v!!
            v = foo()
        }
    }
}

fun c18(x: String?) {
    var v = x
    if (v != null) {
        while (cond()) {
            v!!
        }
        v!!
    }
}

fun c19(x: String?) {
    var v = x
    if (v != null) {
        repeat(3) {
            v!!
            v = foo()
        }
        v!!
    }
}

fun c20(x: String?) {
    var v = x
    if (v != null) {
        run {
            v!!
            v = foo()
        }
        v!!
    }
}

fun c21(x: String?) {
    run {
        if (x == null) return
    }
    x!!
}

fun c22(x: String?, l: List<Int>) {
    l.forEach {
        if (x == null) return
    }
    x!!
}

fun c23(x: Any?) {
    when (x) {
        is String -> use(x.length)
        null -> x!!
        else -> x!!
    }
}

fun c24(x: Any?) {
    when (val y = x) {
        null -> {}
        is String -> { use(x.length); use(y.length) }
        else -> { y!! }
    }
    x!!
}

fun c25(x: String?): Int {
    val r = x?.let { return 1 }
    x!!
    return 2
}

fun c26(x: String?) {
    val n = x?.length ?: 0
    x!!
}

fun c27(x: String?) {
    if (x.isNullOrEmpty()) {
        x!!
    } else {
        x!!
    }
}

fun c28(x: String?) {
    if (x?.isEmpty() == true) x!!
}

fun c29(x: String?) {
    if (x?.isEmpty() == false) x!!
}

fun c30(x: String?) {
    if (x?.isEmpty() != true) x!!
}

fun c31(x: String?) {
    if (x?.length == 3) x!!
}

fun c32(x: String?, n: Int?) {
    if (x?.length == n) x!!
}

fun c33(x: String?) {
    if (x?.length != null) x!! else x!!
}
