package c14

fun f(enabled: Boolean, shouldLog: Boolean) {
    if (shouldLog) println(enabled)
}

fun test() {
    f(true, true)
}
