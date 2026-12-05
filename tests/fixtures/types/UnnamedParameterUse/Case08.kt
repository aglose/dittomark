package c8

fun f(enabled: Boolean, active: Boolean) {
    if (enabled) println(active)
}

fun test(enabled: Boolean, active: Boolean) {
    f(enabled, active)
}
