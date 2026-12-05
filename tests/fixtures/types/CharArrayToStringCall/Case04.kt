package c4

fun f(ca: CharArray?, s: String) {
    println("$ca")
    println("${ca}")
    println(ca.toString())
    println(ca?.toString())
    println(s + ca)
    println(ca + s)
    println("a" + ca)
    println("a" plus ca)
}
