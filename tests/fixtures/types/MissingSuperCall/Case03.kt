package p
annotation class Ann
open class Foo {
    open fun x() {}
}
open class Bar: Foo() {
    @Ann
    override fun x() {
        super.x()
        println("Bar")
    }
}
class Baz: Bar() {
    override fun x() {
        println("Baz")
    }
}
