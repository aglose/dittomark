package c11

class SuspendingIterator {
    suspend operator fun iterator(): Iterator<Any> = iterator { yield("value") }
}

fun coroutine(block: suspend () -> Unit) {}

suspend fun bar() {
    val lazyValue: String by lazy {
        coroutine {
            SuspendingIterator().iterator()
        }
        "Hello"
    }
}
