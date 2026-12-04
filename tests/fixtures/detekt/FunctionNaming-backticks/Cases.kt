package cases

class Foo {
    fun `name with back ticks`() {
    }
    fun plain() {}
    fun `x`() {}
}
fun Foo(): Foo = Foo()
fun `Foo`(x: Int): Foo = Foo()
fun `Foo`(x: Long): `Foo` = Foo()
