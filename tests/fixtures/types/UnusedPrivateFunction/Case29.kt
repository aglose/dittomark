package c29

open class A {
    companion object {
        private operator fun invoke(i: Int): Int = i
        private operator fun invoke(i: Int, j: Int): Int = i
    }
    val answer = A(1, 1)
}
