package c6

fun x(a: Int) {
    println("something")
    if (a < 0) throw kotlin.IllegalStateException()
}
