package c9

fun f(enabled: Boolean, active: Boolean) {
    if (enabled) println(active)
}

fun test(enabled: Boolean, active: Boolean) {
    f(active, enabled)
}
