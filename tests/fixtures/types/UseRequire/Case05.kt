package c5

fun x(a: Int) {
    if (a < 0) throw kotlin.IllegalArgumentException()
    println("something")
}
