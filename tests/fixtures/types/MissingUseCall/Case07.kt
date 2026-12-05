package c7

class Closeable {
    fun close() {
        // closing the class
    }
}

class AutoCloseable {
    fun close() {
        // closing the class
    }
}

fun test() {
    val myCloseable1 = Closeable()
    val myCloseable2 = AutoCloseable()
}
