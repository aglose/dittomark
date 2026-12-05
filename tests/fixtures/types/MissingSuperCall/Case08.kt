package c8

annotation class Ann
interface A {
    @Ann
    fun f() {}
}
interface B {
    fun f() {}
}
class X : A, B {
    override fun f() {
        super<A>.f()
    }
}
