package c5

interface I

abstract class A {
    // Added non-abstract member to ensure this A class does not get reported
    val nonAbstractMember: Int = 2

    abstract val i: Int
}
abstract class B: I, A()
