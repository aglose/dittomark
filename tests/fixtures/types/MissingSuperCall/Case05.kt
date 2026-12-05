package c5

annotation class Ann
open class Foo {
    @Ann
    open fun x() {}
}
open class Bar: Foo() {
    override fun x() {
        super.x()
        println("Bar")
    }
}
class Baz: Bar() {
    override fun x() {
        super.x()
        println("Baz")
    }
}
