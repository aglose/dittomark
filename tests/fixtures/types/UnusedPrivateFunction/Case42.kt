package c42

class Test {
    private operator fun Foo.plus(other: Foo): Foo = Foo(value + other.value)

    inner class Foo(val value: Int) {
        fun double(): Foo = this + this
    }
}
