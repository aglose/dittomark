class Foo(var value: Int) {
    operator fun inc() = Foo(value + 1)
    operator fun dec() = Foo(value - 1)
}

var Int.foo: Foo
    get() = Foo(value = this)
    set(value) {}

fun test() {
    var a = 2.foo
    val b = ++(a.value)
    val c = ++(a.value.foo.value)
    val d = ++(a.value.foo)
}
