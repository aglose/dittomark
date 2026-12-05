package c1

val s = "a string"
val b = s === "something"
fun f(other: String) = s === other
fun g(other: String) = if (s === other) 1 else 2
