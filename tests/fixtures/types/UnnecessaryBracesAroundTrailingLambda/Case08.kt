package c8

suspend fun foo(p: suspend (Int, () -> Int) -> Unit) {
    p(1) { 2 }
}
