private class Foo
private var a = bar<Foo>()

fun <T> bar(): T {
    throw Exception()
}
