package c16

fun interface Sam {
    fun foo()
}
val a = object : Sam {
    override fun foo() {
    }
    fun bar() {
    }
}
