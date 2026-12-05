package c50

class Foo(private val text: String) {
    fun length(): Int {
        val count = text.length
        return count
    }
}
