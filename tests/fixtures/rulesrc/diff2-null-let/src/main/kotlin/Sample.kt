package sample

val inferred = 1

val typed: Int = 2

val other: String = ""

class Holder {
    val nullable: Int? = null
    var counter = 0
}

val anonymous = fun(x: Int): Int = x + 1

val literal = object : Runnable {
    override fun run() {}
}

object Named
