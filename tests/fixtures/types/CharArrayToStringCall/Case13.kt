package c13

fun f(ca: CharArray, i: Int) {
    var s = ""
    s += ca
    s = s + ca
    val t: String = "x" + ca + "y"
    val u = 1 + i + ca.size
    println(i.toString() + ca + s)
}
