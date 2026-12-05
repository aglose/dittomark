package c12

fun CharArray.toString(x: Int): String = ""

fun f(ca: CharArray) {
    println(ca.toString(1))
    println(ca.toString())
}

class Mine {
    override fun toString() = "m"
}

fun g(m: Mine, ca: CharArray) {
    println("$m $ca")
    println("" + m)
}
