package c6

class SomeBusinessException: Exception()
fun x(a: Int) {
    if (a < 0) throw SomeBusinessException()
    println("something")
}
