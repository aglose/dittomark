package c9

class A(block: () -> Unit)
fun foo() = A({ println() })
