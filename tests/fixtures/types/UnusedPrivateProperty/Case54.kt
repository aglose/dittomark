package c54

class Foo(private val text: String) {
    inner class Bar {
        val count: Int = text.length
    }
}
