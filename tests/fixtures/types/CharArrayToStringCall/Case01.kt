package c1

fun main() {
    val s = ""
    val charArray = "hello".toCharArray()

    println("$s$charArray")
    println(charArray.toString())
    println(s + charArray)

    println("$s${"hello".toCharArray()}")
    println("hello".toCharArray().toString())
    println(s + "hello".toCharArray())
}
