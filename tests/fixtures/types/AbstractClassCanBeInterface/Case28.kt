package c28

abstract class A(val i: Int) {
    abstract fun f()
}

abstract class B : A(0) {
    fun g() {}
}
