package app.pkg.util

fun assert(value: Boolean, message: String = "") {
    if (!value) throw IllegalStateException(message)
}
