package c12

fun test(throwable: Throwable) {
    if (throwable !is NumberFormatException) throw IllegalArgumentException(throwable)
}
