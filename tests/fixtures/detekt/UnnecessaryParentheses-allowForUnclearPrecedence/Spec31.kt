class Foo(var value: Int) {
    operator fun inc() = Foo(value + 1)
}

var Int.foo: Foo
    get() = Foo(value = this)
    set(value) {}

fun test() {
    var a = 2.foo
    val violation1 = ((++a).value)
    val violation2 = (++(a.value))
    val violation3 = ++((a.value))
}
