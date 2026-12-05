package c9

fun f(a: Any, b: Any?) {
    if (a is CharArray) {
        println(a.toString())
        println("$a")
        println("" + a)
    }
    if (b is CharArray) println("$b")
    val c = a as CharArray
    println("$c")
}
