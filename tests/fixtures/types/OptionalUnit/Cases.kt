package optunit

fun <T> genericFun(): T = TODO()

fun explicitUnitBlock(): Unit {
    println(1)
}

fun explicitUnitExpr(): Unit = println(1)

fun explicitUnitQualified(): kotlin.Unit {
    println(1)
}

fun explicitNothing(): Unit = TODO()

fun explicitThrow(): Unit = throw RuntimeException()

fun explicitGeneric(): Unit = genericFun()

fun inferredUnitExpr() = Unit

open class Base {
    open fun over() = Unit
}

class Sub : Base() {
    override fun over() = Unit
}

fun blockWithExtraUnit(flag: Boolean) {
    Unit
    println(1)
    if (flag) {
        Unit
    }
    val x = if (flag) {
        println(1)
        Unit
    } else {
        Unit
    }
    val y = run {
        println(2)
        Unit
    }
    val z = run {
        Unit
    }
    val w = run {
        var a = 1
        a = 2
        Unit
    }
    val u = run {
        if (flag) println(1)
        Unit
    }
    val u2 = run {
        if (flag) println(1) else println(2)
        Unit
    }
    val fn1: () -> Unit = { Unit }
    val fn2: () -> Any = { Unit }
    listOf(1).forEach { Unit }
    val a1: Any = run { Unit }
    println("$x $y $z $w $u $u2 $fn1 $fn2 $a1")
}

interface Iface {
    fun abstractUnit(): Unit
}

@Suppress("OptionalUnit")
fun suppressed(): Unit {}
