package c18

fun interface Sam {
    fun foo()
}
val a = object : Sam {
    init {
    }
    override fun foo() {
    }
}
