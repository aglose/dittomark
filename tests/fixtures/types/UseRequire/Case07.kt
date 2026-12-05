package c7

fun x(a: Int, cause: Exception) {
    if (a < 0) {
        throw IllegalArgumentException("message", cause)
    }
}
