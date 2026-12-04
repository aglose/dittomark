package c55

class Foo(private val text: String) {
    fun length(): Int {
        class Bar {
            val count: Int = text.length
        }
        return Bar().count
    }
}
