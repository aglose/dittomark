package c29

fun f(a: Int, e: Exception?) {
    if (a > 0) throw e ?: IllegalArgumentException("fallback")
    if (a > 1) throw wrap(IllegalArgumentException("x"))
}

fun wrap(e: Exception) = e
