package c44

class A {
    val i: Int get() = 1 + 2
    val c: Char? get() = "".first() ?: throw IllegalArgumentException("getter")
}
