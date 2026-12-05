package c48

class Foo(private val text: String) {
    val count: Int = run {
        val local = text.length
        local
    }
}
