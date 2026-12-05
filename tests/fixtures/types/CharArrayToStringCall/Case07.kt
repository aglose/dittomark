package c7

fun f(w: java.io.CharArrayWriter, str: java.lang.String) {
    println(w.toCharArray().toString())
    println("" + w.toCharArray())
    println("${w.toCharArray()}")
    println(str.toCharArray().toString())
    println("" + str.toCharArray())
}
