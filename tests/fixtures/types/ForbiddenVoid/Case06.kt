package c6

abstract class A {
    abstract fun method(param: String)
}

class B : A() {
    override fun method(param: String) {
        val a: Void? = null
    }
}
