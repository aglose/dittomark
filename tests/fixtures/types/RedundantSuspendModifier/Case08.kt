package c8

interface SuspendInterface {
    suspend fun empty()
}

class SuspendClass : SuspendInterface {
    override suspend fun empty() {
        println("hello world")
    }
}
