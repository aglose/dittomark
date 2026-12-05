package c18

fun f(enabled: Boolean, level: Int, shouldLog: Boolean) {
    if (shouldLog) println(level.toString() + enabled.toString())
}

fun test(level: Int) {
    f(true, level, false)
}
