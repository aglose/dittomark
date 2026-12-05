package c33

class A
class B {
    companion object {
        private operator fun A.invoke(i: Int): Int = i
    }
    val answer = A()(1)
}
