package c2

var s: String? = "a string"
val b1 = s === "something"
val b2 = "something" === s
fun f(other: String) = s === other
fun g(other: String?) = s === other
