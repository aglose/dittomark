package c19

fun normalBlock(lambda: () -> Unit) {
    lambda()
}

fun test() {
    normalBlock {
        suspend fun test() {
            Thread.sleep(1000L)
        }
    }
}
