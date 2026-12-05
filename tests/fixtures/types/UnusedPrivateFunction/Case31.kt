package c31

class A
private operator fun A.invoke(i: Int): Int = i
private operator fun A.invoke(i: Int?): Int = i ?: 0
val nullableInt: Int? = if (System.currentTimeMillis() % 2 == 0L) 0 else null
fun answer() = A()(nullableInt)
val answer = answer()
