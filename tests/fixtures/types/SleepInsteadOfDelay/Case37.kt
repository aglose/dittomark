package c37

suspend fun test() {
    fun testInner() {
        synchronized(Unit) {
            Thread.sleep(1000)
        }
    }
}
