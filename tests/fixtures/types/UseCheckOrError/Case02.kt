package c2

fun x(a: Int) {
    println("something")
    if (a < 0) {
        throw IllegalStateException()
    }
}
