package c52

class Foo(private val text: String, other: Foo?) {
    val count: Int = other?.text?.length ?: 0
}
