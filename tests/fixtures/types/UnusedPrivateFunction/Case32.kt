package c32

class A
class B {
    private operator fun A.invoke(i: Int): Int = i
    val answer = A()(1)
}
