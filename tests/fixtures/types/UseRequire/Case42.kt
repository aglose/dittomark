package c42

fun f(a: Int) {
    label@ for (i in 0..a) {
        if (i > 2) throw IllegalArgumentException("in labeled loop")
    }
    try {
        if (a > 0) throw IllegalArgumentException("in try")
    } catch (e: Exception) {
        throw IllegalArgumentException("in catch")
    }
}
