package c9

fun test(foo: Foo) {
    foo.apply {
        bar.bar()
    }
}

class Foo(val bar: Bar)

class Bar {
    fun bar() {}
}
