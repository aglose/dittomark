package c8

fun x(a: Int) {
    if (a < 0) {
        println("bang!")
        throw IllegalArgumentException()
    }
    println("something")
}
