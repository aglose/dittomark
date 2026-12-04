class Foo(var value: Int) {
    operator fun inc() = Foo(value + 1)
}

var Int.foo: Foo
    get() = Foo(value = this)
    set(value) {}

fun test() {
    val violation = ++(2.foo)
}
