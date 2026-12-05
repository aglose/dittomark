package c9

abstract class Parent {
    abstract fun abstractFun(arg: Any)
    open fun openFun(arg: Any): Int = 0
}

class Child : Parent() {
    override fun abstractFun(arg: Any) {
        println(arg)
    }

    override fun openFun(arg: Any): Int {
        println(arg)
        return 1
    }
}
