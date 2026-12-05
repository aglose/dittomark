package c9

annotation class Ann
open class Foo {
    @Ann
    open fun x() {}
    fun y() {}
}
class Bar: Foo() {
    override fun x() {
        super.y()
    }
}
