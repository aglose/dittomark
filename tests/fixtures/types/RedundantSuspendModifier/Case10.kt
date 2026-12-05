package c10

class SuspendingIterator {
    suspend operator fun iterator(): Iterator<Any> = iterator { yield("value") }
}

suspend fun bar() {
    for (x in SuspendingIterator()) {
        println(x)
    }
}
