package c5

interface Interface {
    suspend fun foo(): Int = 0
}

class Impl : Interface {
    override suspend fun foo(): Int {
        kotlinx.coroutines.delay(1000)
        return 1
    }
}
