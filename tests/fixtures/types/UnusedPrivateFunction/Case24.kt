package c24

object Test {
    private operator fun invoke(i: Int): Int = i

    fun answer() = Test(1)
}

val answer = Test.answer()
