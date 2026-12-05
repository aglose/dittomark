package c9

open class Base {
    open fun base(): Unit = println("Hello Unit")
}
class Derived : Base() {
    override fun base() = println("Hello Unit")
}
