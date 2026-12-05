package c10

fun foo(vararg i: Int) {}
fun bar(a: Int, b: Int, c: Int, vararg s: String) {}
fun test() {
    foo(1, 2, 3, 4, 5)
    bar(1, 2, 3, "a")
}
