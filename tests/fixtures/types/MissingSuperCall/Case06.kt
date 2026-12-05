package c6

annotation class Ann
open class Foo {
    open fun x() {}
}
class Bar: Foo() {
    override fun x() {
        println("Bar")
    }
}
