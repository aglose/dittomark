package c9

class Foo

fun Foo.require(b: Boolean) {}

fun f(x: Int?, foo: Foo) {
    foo.require(x != null)
    with(foo) { require(x != null) }
}
