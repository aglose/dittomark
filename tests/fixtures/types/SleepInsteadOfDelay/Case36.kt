package c36

class OhBoy {
    private val lock = Object()

    fun get(a: Int, b: Int) {
        synchronized(lock) {
            Thread.sleep(500)
        }
    }
}
