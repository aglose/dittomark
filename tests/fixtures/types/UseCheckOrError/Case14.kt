package c14

fun test(throwable: Throwable) {
    when(throwable) {
        is NumberFormatException -> println("a")
        else -> throw IllegalStateException(throwable.toString())
    }
}
