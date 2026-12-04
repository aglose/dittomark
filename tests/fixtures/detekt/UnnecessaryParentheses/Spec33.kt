class Foo(var value: Int) {
    operator fun inc() = Foo(value + 1)
    operator fun dec() = Foo(value - 1)
}

var Int.foo: Foo
    get() = Foo(value = this)
    set(value) {}

fun test() {
    var a = 2.foo
    val noViolations = ++a.value
    val noViolations1 = (++a).value
}
