package c12

interface Sam {
    fun foo()
}
val a = object : Sam {
    override fun foo() {
    }
}
