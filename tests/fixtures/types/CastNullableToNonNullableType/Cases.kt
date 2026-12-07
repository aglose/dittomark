package castnn

typealias NStr = String?
typealias NNStr = String

fun cases(x1: String?, x2: String?, x3: String?, a: String, n: NStr) {
    val c1 = x1 as String
    val c2 = x2 as? String
    val c3 = null as String
    val c4 = x2 as String?
    val c5 = x2 as NStr
    val c6 = x2 as NNStr
    val c7 = n as CrossNN
    val c8 = crossNullable() as Int
    val c9 = a?.length as Int
    val c10 = (a?.length) as Int
    val c11 = x3?.length as Int
    if (x3 != null) {
        val c12 = x3 as String
    }
}

fun <T> castUnbounded(x: Any?) = x as T
fun <T : Any> castNonNullBound(x: Any?) = x as T
fun <T : Number> castWhereBound(x: Any?) where T : Comparable<T> = x as T

fun platformSafeCall() {
    val j = System.getProperty("k")
    val p1 = j?.length as Int
}

fun platformCastOnly() {
    val j = System.getProperty("k")
    val p2 = j as String
}
