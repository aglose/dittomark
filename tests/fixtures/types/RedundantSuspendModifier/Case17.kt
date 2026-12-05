package c17

suspend fun bar(foo: suspend () -> Unit) {
    foo()
}
