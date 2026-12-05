package c8

fun f() {
    val digits = 1234.let {
        check(it > 0) {
            println("error")
        }
    }
}
