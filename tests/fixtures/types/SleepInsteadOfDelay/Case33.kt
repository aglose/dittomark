package c33

suspend fun test(bool: Boolean) {
    when(bool) {
        true -> {
            Thread.sleep(1000L)
        }
        false -> {
            Thread.sleep(1000L)
        }
    }
}
