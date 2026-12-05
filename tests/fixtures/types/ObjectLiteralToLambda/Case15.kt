package c15

abstract class First {
    abstract fun foo()
}
fun interface Second {
    fun foo()
}

val a: First = object : First(), Second {
    override fun foo() {
    }
}
