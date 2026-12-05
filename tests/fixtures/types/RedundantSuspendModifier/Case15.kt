package c15

class Foo {
    suspend operator fun get(ms: Long): Unit = kotlinx.coroutines.delay(ms)
}

suspend fun bar() {
    val foo = Foo()
    foo[1234L]
}
