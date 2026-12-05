package c3

fun interface Sam {
    fun foo()
}
object B {
    init {
        object : Sam {
            override fun foo() {
            }
        }
    }
}
