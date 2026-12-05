package c8

fun f(ca: CharArray, o: Any) {
    println(ca.toString().length)
    println(ca.toString().toString())
    println("${ca.toString()}")
    println("${ca.size}")
    println("$o")
    val x = StringBuilder().append(ca).append(ca.toString())
    val y = buildString { append(ca); append("$ca") }
}
