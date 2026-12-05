package c2

fun interface Sam {
    fun foo()
}
fun bar() {
    object : Sam {
        override fun foo() {
        }
    }
}
