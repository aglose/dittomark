package c4

fun f() {
    val a: Int? = null
    a?.apply({
        plus(1)
    })
}
