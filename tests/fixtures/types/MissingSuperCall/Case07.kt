package foo

annotation class Bar

open class ParentClass {
    @Bar
    open fun someMethod(arg: Int) {
    }
    @Bar
    open fun someMethod(b: Boolean) {
    }
}

class MyClass : ParentClass() {
    override fun someMethod(arg: Int) {
        super.someMethod(arg)
        println()
    }
    override fun someMethod(b: Boolean) {
        if (b) {
            super.someMethod(b)
        }
        println()
    }
}
