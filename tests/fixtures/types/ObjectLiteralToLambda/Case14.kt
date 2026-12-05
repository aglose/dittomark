package c14

fun interface First {
    fun foo()
}
interface Second

val a: First = object : First, Second {
    override fun foo() {
    }
}
