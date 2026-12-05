package c13

abstract class Base {
    abstract class Nested
}

abstract class Derived : Base() {
    fun f() {}
}
