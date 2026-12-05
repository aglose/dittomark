package c5

fun b(i: Int?) {}

fun main() {
    val a: Int? = null
    b(a.apply {
        toString()
    })
}
