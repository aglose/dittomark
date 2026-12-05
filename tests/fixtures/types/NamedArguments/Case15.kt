package c15

fun foo(a: Int, b: Int, c: Int, block: ((Int) -> Int)) {}

fun test() {
    foo(a = 1, b = 2, 3) { it }
}
