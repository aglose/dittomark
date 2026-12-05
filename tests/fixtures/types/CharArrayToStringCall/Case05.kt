package c5

fun f(ca: CharArray?, s: String, o: Any?) {
    println(ca == ca)
    println(ca ?: "x")
    println(o.toString() + ca)
    println(ca.contentToString())
    println(ca?.size)
    println(String(ca!!))
    println(ca!!.toString())
}
