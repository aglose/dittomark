package c14

class Foo {
    suspend operator fun invoke(ms: Long): Unit = kotlinx.coroutines.delay(ms)
}

suspend fun bar() {
    val foo = Foo()
    foo(1234L)
}
