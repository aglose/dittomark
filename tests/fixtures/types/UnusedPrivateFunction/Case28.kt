package c28

open class A
class B : A()
private operator fun A.invoke(i: Int): Int = i
val answer = B()(1)
