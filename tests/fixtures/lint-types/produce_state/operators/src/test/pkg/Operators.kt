package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.ProduceStateScope
import androidx.compose.runtime.produceState

class H
operator fun H.get(s: ProduceStateScope<Int>): Int = 0
operator fun H.set(s: ProduceStateScope<Int>, v: Int) {}
operator fun H.plus(s: ProduceStateScope<Int>): H = this
operator fun H.contains(s: ProduceStateScope<Int>): Boolean = true
infix fun H.with2(s: ProduceStateScope<Int>) {}
operator fun ProduceStateScope<Int>.unaryMinus(): Int = 0
operator fun ProduceStateScope<Int>.not(): Boolean = true
operator fun ProduceStateScope<Int>.invoke() {}
operator fun ProduceStateScope<Int>.component1(): Int = 0
operator fun ProduceStateScope<Int>.component2(): Int = 0
operator fun H.invoke(s: ProduceStateScope<Int>) {}
class Inv { operator fun invoke(s: MutableState<Int>) {} }
operator fun H.plusAssign(s: ProduceStateScope<Int>) {}
open class Base(s: ProduceStateScope<Int>? = null)
open class Plain
interface Iface

@Composable
fun Operators(h: H, inv: Inv, ms: MutableState<Int>) {
    val a = produceState(0) { h[this] }
    val b = produceState(0) { h[this] = 1 }
    val c = produceState(0) { h + this }
    val d = produceState(0) { this in h }
    val e = produceState(0) { h with2 this }
    val f = produceState(0) { -this }
    val g = produceState(0) { !this }
    val i = produceState(0) { this() }
    val j = produceState(0) { val (x, y) = this }
    val k = produceState(0) { h(this) }
    val l = produceState(0) { inv(ms) }
    val m = produceState(0) { h += this }
    val n = produceState(0) { object : Base() {} }
    val o = produceState(0) { object : Plain() {} }
    val p = produceState(0) { object : Iface {} }
    val q = produceState(0) { class Local : Base(); Local() }
    val r = produceState(0) { class Local2 : Plain() }
    val s = produceState(0) { listOf(this).forEach { (x, y) -> } }
    val t = produceState(0) { h.with2(this) }
    val u = produceState(0) { val o = object { val x = 1 } }
}
