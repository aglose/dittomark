package c7

class SomeBusinessException: Exception()

fun x(a: Int) {
    println("something")
    if (a < 0) throw SomeBusinessException()
}
