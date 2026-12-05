package c5

fun x(a: Int) {
    println("something")
    if (a < 0) throw java.lang.IllegalStateException()
}
