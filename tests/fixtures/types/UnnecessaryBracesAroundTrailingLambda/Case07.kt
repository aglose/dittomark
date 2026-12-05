package c7

suspend fun foo(p: suspend (Int, () -> Int) -> Unit) {
    p(1, { 2 })
}
