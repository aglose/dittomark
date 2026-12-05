package c27

abstract class A {
    abstract val i: Int
    fun f() {}
}

abstract class B : A() {
    fun g() {}
}
