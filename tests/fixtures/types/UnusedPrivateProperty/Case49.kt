package c49

class Foo(private val text: String) {
    val holder = object {
        val count: Int = text.length
    }
}
