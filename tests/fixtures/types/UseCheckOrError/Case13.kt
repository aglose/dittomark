package c13

fun test(throwable: Throwable) {
    when(throwable) {
        is NumberFormatException -> println("a")
        else -> throw IllegalStateException("b", throwable)
    }
}
