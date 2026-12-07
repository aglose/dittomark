package case01

import java.math.BigDecimal
import kotlin.system.measureTimeMillis

open class Base {
    open fun baseFun() {}
}

class Sub : Base() {
    override fun baseFun() {}
}

class Target {
    var prop: Int = 0
    fun foo() {}
    fun bar() {}
    fun overloaded(x: Int) {}
    fun overloaded(x: String) {}
}

class Vec(val x: Int) {
    operator fun plus(other: Vec): Vec = Vec(x + other.x)
    operator fun unaryMinus(): Vec = Vec(-x)
    operator fun inc(): Vec = Vec(x + 1)
    operator fun plusAssign(other: Vec) {}
}

fun topFun(s: String, block: (Int) -> Unit) {}
fun noReason() {}

fun defaultsTest() {
    print("hello")
    println("world")
    kotlin.io.println(1)
    BigDecimal(1.0)
    BigDecimal("1.0")
    BigDecimal(1)
    BigDecimal.valueOf(1.0)
    measureTimeMillis { }
}

fun customTest(t: Target, sub: Sub, v1: Vec, v2: Vec) {
    t.foo()
    t.bar()
    t.overloaded(1)
    t.overloaded("ok")
    val a = t.prop
    t.prop = 2
    sub.baseFun()
    topFun("a") { }
    val v3 = v1 + v2
    val v4 = -v1
    var v5 = v1
    v5++
    v1 += v2
    noReason()
    val ref = t::foo
    println(a)
    println(v3)
    println(v4)
    println(v5)
    println(ref)
}

@Suppress("ForbiddenMethodCall")
fun suppressedTest() {
    println("suppressed")
}
