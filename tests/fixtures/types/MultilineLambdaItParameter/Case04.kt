package c4

fun foo(f: (Int) -> Unit) {}
fun main() {
    foo {
        println(1)
        println(2)
        val it = 3
        println(it)
    }
}
