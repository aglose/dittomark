package c16

fun f(enabled: Boolean, isFatal: Boolean, shouldLog: Boolean) {
    if (shouldLog) println(isFatal.toString() + enabled.toString())
}

fun test(isFatal: Boolean) {
    f(true, isFatal, false)
}
