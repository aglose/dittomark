package androidx.annotation

annotation class CallSuper

open class ParentClass {
    @CallSuper
    open fun someMethod(arg: Int) {
    }
}

class MyClass : ParentClass() {
    override fun someMethod(arg: Int) {
    }
}
