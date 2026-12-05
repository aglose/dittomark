package c14

fun f(ca: CharArray) = "$ca"

fun g(ca: CharArray) = ca.toString()

fun h(ca: CharArray): String = "" + ca

val top = "x".toCharArray()
val s1 = "$top"
val s2 = top.toString()
