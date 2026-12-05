package c26

abstract class Base {
    abstract val i: Int
    abstract fun f()
    fun f1() {}
}

abstract class Sub : Base() {
    override val i: Int
        get() = 1

    override fun f() {}

    fun g() {}
}
