package case01

import java.util.Calendar

class Outer {
    class Inner
}

class WithComp {
    companion object {
        fun foo(): Int = 1
    }
}

typealias MyList = java.util.ArrayList<String>

fun topFun(): Int = 1
fun topIgnored(): Int = 2

@java.lang.Deprecated
fun typesAndRefs(
    d: java.util.Date,
    l: java.util.List<String>,
    c: java.util.Calendar,
    inner: Outer.Inner,
    fqInner: case01.Outer.Inner,
    alias: case01.MyList,
) {
    val c1 = java.util.Date::class
    val c2 = case01.WithComp::class
    val c3 = case01.Outer.Inner::class
    val m = kotlin.math.max(1, 2)
    val s = java.lang.System.out
    val w = case01.WithComp.foo()
    val o = case01.Outer()
    val t = case01.topFun()
    val ti = case01.topIgnored()
    val str = "${java.util.Date()}"
    println(c1)
    println(c2)
    println(c3)
    println(m)
    println(s)
    println(w)
    println(o)
    println(t)
    println(ti)
    println(str)
}

fun <Date> shadowedByTparam(d: java.util.Date) {}

fun shadowedByParam(Date: Int, d: java.util.Date) {}

fun receiverIsVar(x: Outer) {
    println(x.toString())
}
