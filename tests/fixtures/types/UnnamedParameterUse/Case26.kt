package c26

fun useLambda(preCondition: () -> Boolean, lambda: () -> Boolean) {
    /* no-op */
}

fun test() {
    useLambda(
        { true },
        { false }
    )
}
