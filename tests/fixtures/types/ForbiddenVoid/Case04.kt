package c4

abstract class A {
    @Suppress("ForbiddenVoid")
    abstract fun method(param: Void) : Void
}

class B : A() {
    override fun method(param: Void) : Void {
        throw IllegalStateException()
    }
}
