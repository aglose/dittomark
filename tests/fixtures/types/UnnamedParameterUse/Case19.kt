package c19

fun f(enabled: Boolean, tag: String, shouldLog: Boolean) {
    if (shouldLog) println(tag + enabled.toString())
}

fun test() {
    f(true, "", true)
}
