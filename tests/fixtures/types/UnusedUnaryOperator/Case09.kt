package c9

data class Foo(val x: Int)
operator fun Foo.plus(other: Foo) = Foo(this.x + other.x)
operator fun Foo.unaryMinus() = Foo(-x)
fun test() {
    val p = Foo(1) + Foo(2)
        - Foo(3)
}
