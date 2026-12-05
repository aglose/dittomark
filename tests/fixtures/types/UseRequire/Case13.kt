package c13

fun test(throwable: Throwable) {
    if (throwable !is NumberFormatException) throw IllegalArgumentException("a", throwable)
}
