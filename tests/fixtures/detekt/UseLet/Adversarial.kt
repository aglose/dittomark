package cases

fun adv(x: Int?, y: Int?): Any? {
    val a = if (x == null) null else x + 1
    val b = if (x != null) x + 1 else null
    val c = if (null == x) null else x + 1
    val d = if (null != x) x + 1 else { null }
    val e = if (x == null) { (null) } else x
    val f = if (x == null) @Suppress("x") null else x
    val g = if (x == null) { null; } else x
    val h = if (x == null) { null } else if (y == null) null else y
    val i = if (x === null) null else x
    val j = if (x !== null) x else null
    val k = if ((x == null)) null else x
    val l = if (x == null || y == null) null else x
    val m = if (x == null) null
    val n = if (x != null) x else null as Int?
    val o = if (x == null) l@ null else x
    val p = if (x == null) { /* c */ null /* d */ } else x
    val q = if (x == /* c */ null) null else x
    val r = if (x == null) { { null } } else x
    val s = if (x == null) 0 else x
    val t = if (x != null) x else { }
    val u = if (x?.let { it == null } == null) null else x
    val v = if (x == null)
        null
    else
        x
    val w = if (x == null) null; else x
    return "${if (x == null) null else x}"
}

class InClass(val x: Int?) {
    val p get() = if (x == null) null else x
    init { if (x != null) println() else null }
    fun f(z: Any? = if (x == null) null else x) = z
    companion object {
        val o = object { val q = if (1 == null) null else 1 }
    }
}

fun suppressed(x: Int?) {
    @Suppress("UseLet")
    val a = if (x == null) null else x
    val b = @Suppress("UseLet") if (x == null) null else x
    val é = "😀"; val c = if (x == null) null else x
}

fun labels(x: Int?) {
    val a = if (x == null) { l@ null } else x
    val b = if (x == null) { @Suppress("x") null } else x
    val c = if (x != null) x else { ((null)) }
    val d = if (x != null) x else { null }.let { it }
}
