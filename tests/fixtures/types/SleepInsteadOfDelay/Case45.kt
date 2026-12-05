package c45

fun foo() {
    val bar: suspend () -> Unit = {
        Thread.sleep(1000)
    }
}
