package own.scopes

class Receiver(val size: Int, val name: String)

open class Base(val v: Int)

fun withReceiver(r: Receiver) {
    val size = 1
    with(r) {
        println(size)
    }
    val name = "x"
    r.apply { println(this.name) }
}

fun superCall() {
    val arg = 1
    val o = object : Base(arg) {}
    println(o)
}

fun defaultParameter() {
    val default = 1
    fun inner(a: Int = default) = a
    println(inner())
}

fun loopRange() {
    val items = listOf(1)
    for (i in items) println(i)
    val subject = 2
    when (subject) {
        else -> {}
    }
}

fun callableReference() {
    val fn = { println() }
    listOf(1).forEach { fn() }
    val counter = 0
    println(::counter)
}

fun tryFinally() {
    try {
        val inTry = 1
    } finally {
        println()
    }
}

fun backtick() {
    val `with space` = 1
    println(`with space`)
    val `unused one` = 2
}

fun lambdaParams() {
    listOf(1 to 2).forEach { (a, b) -> println(a) }
    mapOf(1 to 2).forEach { (key, _) -> println(key) }
    listOf(1).map { x -> 1 }
}
