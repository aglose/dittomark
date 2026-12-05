package c4

fun interface Sam<T> {
    fun foo(): T
}
val a = object : Sam<Int> {
    override fun foo(): Int {
        return 1
    }
}
