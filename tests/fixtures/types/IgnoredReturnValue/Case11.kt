package c11

fun returnsInt() = 42

fun f() {
    if (42 == returnsInt()) {}
}
