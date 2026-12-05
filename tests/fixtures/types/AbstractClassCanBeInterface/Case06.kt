package c6

abstract class A {
    abstract fun f()
    val i: Int = 0
}

abstract class B : A() {
    abstract fun g()
}
