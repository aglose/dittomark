package c13

abstract class Something {
    abstract fun foo()
}
val a = object : Something() {
    override fun foo() {
    }
}
