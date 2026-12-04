package adv

class Holder(val any: Any?)

fun semicolons(x: Any): String? {
    val a = if (x is String) { x; } else { null; }
    val b = if (x is String) { x;; } else null
    val c = if (x is String) { ; x } else null
    return a ?: b ?: c
}

fun comments(x: Any): String? {
    val a = if (x is String) /* c */ x /* d */ else /* e */ null
    val b = if (x is String) { x /** trailing doc */ } else null
    val c = if (x is String) { x } else { /** doc */ null }
    val d = if (x is String) { x } else { null // line
    }
    val e = if (x is String) /** doc */ x else null
    val f = if (x is String) { /* c */ x } else { null /* c */ }
    return a ?: b ?: c ?: d ?: e ?: f
}

fun shapes(x: Any, h: Holder): Any? {
    val a = if (x is String) (x) else null
    val b = if (x is String) x else (null)
    val c = if (h.any is String) h.any else null
    val d = if (x !is String) null else x
    val e = if (x !is String) { null } else { x }
    val f = if (x is String?) x else null
    val g = if (x is List<*>) x else null
    val h2 = if (x is String) x else null ?: "y"
    val i = if (x is String) x else if (x is Int) x else null
    val j = if (x is String) {
        x
    } else {
        null
    }
    val k = if (x is String) { { x } } else null
    val l = if (x is String) x
    else null
    return listOf(a, b, c, d, e, f, g, h2, i, j, k, l)
}

fun nested(x: Any, flag: Boolean): Any? {
    val a = listOf(1).map { if (x is String) x else null }
    val b = when {
        flag -> if (x is String) x else null
        else -> null
    }
    val c = when (x) {
        is Int -> if (x is Int) x else null
        else -> null
    }
    val d = "${if (x is String) x else null}"
    val e = object {
        fun g() = if (x is String) x else null
    }
    val f = try { if (x is String) x else null } catch (t: Throwable) { null }
    fun local(y: Any) = if (y is String) y else null
    return listOf(a, b, c, d, e, f, local(x))
}

fun insideIf(x: Any, flag: Boolean): Any? {
    if (flag) {
        val inner = listOf(1).map { if (x is String) x else null }
        return inner
    }
    val y = if (flag) object { val p = if (x is String) x else null } else null
    return if (run { if (x is String) x else null } != null) 1 else null
}

class Members(val x: Any) {
    val p = if (x is String) x else null
    val q: String?
        get() = if (x is String) x else null
    init {
        val r = if (x is String) x else null
    }
    fun dflt(y: Any = 1, z: Any? = if (y is String) y else null) = z
    companion object {
        fun c(x: Any) = if (x is String) x else null
    }
}

enum class E(val v: Any?) {
    A(1) {
        override fun f(x: Any) = if (x is String) x else null
    };
    abstract fun f(x: Any): Any?
}

fun labels(x: Any): Any? {
    val a = if (x is String) l@ x else null
    val b = if (x is String) @Suppress("x") x else null
    val c = if (x is `String`) x else null
    val `y` = x
    val d = if (`y` is String) `y` else null
    val e = if (`y` is String) y else null
    val f = if (`x` is String) `x` else null
    return listOf(a, b, c, d, e, f)
}

@Suppress("SafeCast")
fun suppressed(x: Any) = if (x is String) x else null

fun statement(x: Any) {
    if (x is String) x else null
    if (x is String) { x } else { null }
}
