package c27

fun useLambda(preCondition: () -> Boolean, lambda: () -> Boolean) {
    /* no-op */
}

fun test() {
    useLambda(
        { true },
        { false }
    )
}
