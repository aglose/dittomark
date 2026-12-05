package c6

fun foo(p: (Int, suspend () -> Int) -> Unit) {
    p(1) { 2 }
}
