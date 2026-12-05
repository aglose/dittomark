package c9

abstract class A {
    abstract val x: Int
    internal class InternalImpl {
        val data: Int = 42
    }
}
