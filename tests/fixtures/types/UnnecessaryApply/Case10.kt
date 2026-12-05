package c10

fun test(foo: Foo) {
    foo.apply {
        this.bar.bar()
    }
}

class Foo(val bar: Bar)

class Bar {
    fun bar() {}
}
