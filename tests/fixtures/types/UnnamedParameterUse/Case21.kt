package c21

fun f(tag: String, enabled: Boolean, shouldLog: Boolean) {
    if (shouldLog) println(tag + enabled.toString())
}

fun test() {
    f("", enabled = true, true)
}
