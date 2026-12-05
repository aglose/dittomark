package c1

fun interface Sam {
    fun foo()
}
val a = object : Sam {
    override fun foo() {
    }
}
