package c9

expect class Foo {
    suspend fun bar()
}

actual class Foo {
    actual suspend fun bar() {}
}
