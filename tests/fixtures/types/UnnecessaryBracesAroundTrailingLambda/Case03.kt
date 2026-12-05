package c3

fun foo(p: (Int, () -> Int) -> Unit) {
    p(1) { 2 }
}
