package c30

class A
private operator fun A.invoke(i: Int): Int = i
private operator fun A.invoke(i: Int?): Int = i ?: 0
fun answer() = A()(9)
val answer = answer()
