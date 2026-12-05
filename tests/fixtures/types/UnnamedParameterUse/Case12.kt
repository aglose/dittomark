package c12

fun f(enabled: Boolean, active: Boolean) {
    if (enabled) println(active)
}

fun test(allowed: Boolean, active: Boolean) {
    f(allowed, active)
}
