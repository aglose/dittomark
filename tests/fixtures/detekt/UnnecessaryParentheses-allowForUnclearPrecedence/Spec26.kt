class Foo(val value: Int) {
  operator fun unaryMinus() = Foo(value * -value)
  operator fun unaryPlus() = Foo(value * -value)
}

val Int.foo: Foo get() = Foo(value = this)

fun test() {
    val a = -2.foo
    val b = (-2).foo
    val c = +2.foo
    val d = (+2).foo

    val e = -2.foo.value.foo
    val f = (-2).foo.value.foo
}
