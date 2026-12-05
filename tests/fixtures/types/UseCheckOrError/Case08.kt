package c8

fun missing(cause: Exception): Nothing {
    if  (cause != null) {
        throw IllegalStateException("message", cause)
    }
    throw Exception()
}
