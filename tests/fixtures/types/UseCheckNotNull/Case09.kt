package c9

class Foo

fun Foo.check(b: Boolean) {}

fun f(x: Int?, foo: Foo) {
    foo.check(x != null)
    with(foo) { check(x != null) }
}
