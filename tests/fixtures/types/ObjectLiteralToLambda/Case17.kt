package c17

fun interface Sam {
    fun foo()
}
val a = object : Sam {
    private var bar = 0
    override fun foo() {
    }
}
