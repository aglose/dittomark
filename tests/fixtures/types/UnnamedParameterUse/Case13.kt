package c13

fun f(enabled: Boolean, shouldLog: Boolean) {
    if (shouldLog) println(enabled)
}

fun test() {
    f(false, true)
}
