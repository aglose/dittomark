package c10

class A(block: () -> Unit)
fun foo() = A { println() }
