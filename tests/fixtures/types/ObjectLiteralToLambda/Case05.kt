package c5

fun interface Sam {
    fun foo()
    fun bar() {}
}
val a = object : Sam {
    override fun foo() {
    }
}
