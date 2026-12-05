package c3

fun main() {
    val s = ""
    val charArray = "hello".toCharArray()

    println("$s${charArray.concatToString()}")
    println(charArray.concatToString())
    println(s + charArray.concatToString())
}
