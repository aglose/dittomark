package javax.annotation

annotation class OverridingMethodsMustInvokeSuper

open class ParentClass {
    @OverridingMethodsMustInvokeSuper
    open fun someMethod(arg: Int) {
    }
}

class MyClass : ParentClass() {
    override fun someMethod(arg: Int) {
    }
}
