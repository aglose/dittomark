abstract class A {
    abstract fun test()
}
abstract class Test : A() {
    override fun test() {}
}
