package cases

fun adv(x: Any?): Boolean {
    val a = x as? String != null
    val b = null != x as? String
    val c = x as? String !== null
    val d = x as? String == null
    val e = (x as? String) != null
    val f = x as? String != (null)
    val g = x as? String? != null
    val h = x as String != null
    val i = x as? String != null && x as? Int != null
    val j = x as? String/* c */!= null
    val k = x
        as? String != null
    val l = x as? List<String> != null
    val m = x as? @Suppress("x") String != null
    val n = "${x as? String != null}"
    val o = listOf(1).any { it as? Int != null }
    val p = x as? String != null != null
    val q = x as? String != x as? Int
    return x as? String != null
}

class InClass(val x: Any?) {
    val p get() = x as? String != null
    init { if (x as? Int != null) println() }
    fun f(z: Boolean = x as? Int != null) = z
    companion object {
        val o = object { val q = 1 as? Int != null }
    }
}

fun suppressed(x: Any?) {
    @Suppress("UnnecessaryTypeCasting")
    val a = x as? String != null
    val b = @Suppress("UnnecessaryTypeCasting") x as? String != null
    val é = "😀"; val c = x as? String != null
}
