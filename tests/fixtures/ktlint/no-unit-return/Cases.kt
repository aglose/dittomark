package cases

fun a(): Unit {
}

fun b(): Unit = Unit

fun c(): kotlin.Unit {
}

fun d() : Unit{
    println()
}

fun Unit.e(): Unit /* c */ {
}

fun <T> f(t: T): Unit where T : Any {
}

fun g(block: () -> Unit): Unit {
    block()
}

fun h(): Unit? {
    return null
}

class K {
    fun i(): Unit {}

    fun j():
        Unit {
    }

    val p: Unit get() = Unit

    fun k(): @Suppress("x") Unit {}
}

interface I {
    fun l(): Unit
}

fun m(): Unit
// comment
{
}

fun n(): Unit;

fun o(): Unit
    = Unit
