package c27

class A
private operator fun A?.invoke(i: Int): Int = i
fun answer() = A()(9)
val answer = answer()
