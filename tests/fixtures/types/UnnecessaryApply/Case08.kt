package c8

fun b(i: Int?) {}

fun main() {
    val a: Int? = null
    a?.apply {
        plus(1)
        plus(2)
    }
    a?.apply {
        plus(1)
        plus(2)
    }
    b(1.apply {
        plus(1)
        plus(2)
    })
}
