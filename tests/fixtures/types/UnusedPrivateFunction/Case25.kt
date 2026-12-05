package c25

class A {
    companion object {
        private operator fun invoke(i: Int): Int = i
    }
    val answer = A(1)
}
