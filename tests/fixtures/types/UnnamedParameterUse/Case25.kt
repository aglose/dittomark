package c25

fun useLambda(lambda: () -> Unit) {
    /* no-op */
}

fun test() {
    useLambda({ 
        /* no-op */
    })
}
