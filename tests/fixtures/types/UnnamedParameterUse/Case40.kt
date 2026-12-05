package c40

fun a(vararg a: String) {
    /* no-op */
}

fun test(arr: Array<String>) {
    a(*arr)
}
