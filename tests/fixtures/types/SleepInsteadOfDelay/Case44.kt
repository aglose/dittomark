package c44

suspend fun foo() {
    val bar: () -> Unit = {
        Thread.sleep(1000)
    }
}
