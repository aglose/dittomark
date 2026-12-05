package c16

class Foo {
    suspend operator fun set(key: String, value: Long): Unit = kotlinx.coroutines.delay(value)
}

suspend fun bar() {
    val foo = Foo()
    foo["key"] = 1234L
}
