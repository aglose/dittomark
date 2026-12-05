package c12

fun bar(a: Int, b: Int, c: Int, vararg s: String) {}
fun test() {
    bar(1, 2, 3, *arrayOf("a"))
}
