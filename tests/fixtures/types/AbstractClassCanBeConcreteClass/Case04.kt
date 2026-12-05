package c4

interface I

@Deprecated("We don't care about this first class")
abstract class A {
    abstract val i: Int
}
abstract class B: A(), I
