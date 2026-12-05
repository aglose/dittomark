package c5

interface I

@Deprecated("We don't care about this first class")
abstract class A {
    abstract val i: Int
}
abstract class B: I, A()
