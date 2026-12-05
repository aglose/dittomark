package c6

interface First {
    fun foo()
}
fun interface Second: First

fun bar() {
    object : Second {
        override fun foo(){
        }
    }
}
