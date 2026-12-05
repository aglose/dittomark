package c7

fun interface Sam {
    fun foo(): Int
}
val a = object : Sam {
    override fun foo() = 3
}
