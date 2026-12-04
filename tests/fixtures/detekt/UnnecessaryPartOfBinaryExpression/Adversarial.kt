package cases

fun adv(a: Boolean, b: Boolean, c: Int, list: List<Int>) {
    if (a || a) {}
    if (a && b && a) {}
    if (a &&
        b &&
        a) {}
    if (a /* x */ || a) {}
    if (c > 1 || c>1) {}
    if (c > 1 || c >= 1) {}
    if ((a || b) && (a || b)) {}
    if ((a || b) && (b || a)) {}
    if ((a || b) || a) {}
    if (a || (b || a)) {}
    if (a || b && a) {}
    if (a && b || a && b) {}
    if (a && (b && a)) {}
    val x = a || a
    val y = list.any { it > 1 || it > 1 }
    val z = "${a || a}"
    if (!a || !a) {}
    if (a or a) {}
    if (a and a) {}
    if (a == b || a == b) {}
    if ("a b" == "" || "ab" == "") {}
    if (a ||
        // comment
        a) {}
    if (list.isEmpty() || list.isEmpty()) {}
    if (list.isEmpty() || list.isEmpty ()) {}
    if (a || b || c > 1 || a) {}
    when {
        a || a -> {}
        else -> {}
    }
    while (a && a) {}
    require(a || a)
}

class InClass(val a: Boolean) {
    val p get() = a || a
    init { if (a && a) {} }
    fun f(z: Boolean = a || a) = z
    companion object {
        val o = object { val q = true || true }
    }
}

fun suppressed(a: Boolean) {
    @Suppress("UnnecessaryPartOfBinaryExpression")
    val x = a || a
    val y = @Suppress("UnnecessaryPartOfBinaryExpression") a || a
    val z = (@Suppress("UnnecessaryPartOfBinaryExpression") a) || a
    val é = "😀"; val w = a && a
}
