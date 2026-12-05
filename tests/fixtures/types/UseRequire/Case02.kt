package c2

fun x(a: Int) {
    if (a < 0) {
        throw IllegalArgumentException()
    }
    println("something")
}
