package fixture

import kotlin.math.max
val afterImport = 1
val consecutive = 2
fun noBlank() = 1

fun blank() = 2
// comment
fun commentBefore() = 3

// comment after blank
fun blankThenComment() = 4
/** doc */
class Documented {
    val first = 1
    val second = 2
    fun f() {
        val local = 1
        fun localFun() = local
        class LocalClass
        val other = 2
        println(max(local, other))
    }
    init {}
    constructor()
    object O
    companion object {
        fun c() = 1
    }
    var x: Int = 1
        get() = field
        set(value) {
            field = value
        }
}

class Empty {
    fun only() = 1
}

fun lambdas() {
    listOf(1).map {
        val y = it
        y
    }
    listOf(1).map { x ->
        fun inner() = x
        inner()
    }
    val anonymous = fun() = 1
    val f = listOf(1).map(fun(v: Int) = v)
    val o = object : Runnable {
        override fun run() {}
    }
    when (val s = anonymous()) {
        else -> s
    }
    run { fun g() = 1 }
}

fun returns(): () -> Int {
    return fun() = 1
}

val withSpaces = 1

fun afterSpaces() = 1
val last = 1 // trailing
fun afterTrailing() = 1
