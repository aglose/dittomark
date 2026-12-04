package app.pkg

import android.view.Gravity
import android.view.Gravity.LEFT
import android.view.Gravity.RIGHT as R

annotation class Side(val value: Int)

/** KDoc mentions [Gravity.LEFT] and [LEFT]. */
@Side(Gravity.LEFT)
class Panel(val start: Int = Gravity.RIGHT) {
    init { use(Gravity.LEFT) }
    val prop: Int get() = Gravity.RIGHT
    companion object { const val C = Gravity.LEFT }
    fun lam() = listOf(1).map { it + Gravity.LEFT }.also { run { use(LEFT) } }
    val obj = object { fun f() = Gravity.RIGHT }
}

fun use(x: Int) = x
fun named(LEFT: Int) = LEFT
fun callNamed() = named(LEFT = 1)
fun local(): Int { val LEFT = 2; return LEFT }
fun alias() = R
fun lambdaParam() = listOf(1).map { LEFT -> LEFT }
fun label(): Int { run LEFT@{ return@LEFT }; return 0 }
fun loop() { for (LEFT in 1..2) use(LEFT) }
fun tryIt() = try { Gravity.LEFT } catch (e: Exception) { Gravity.RIGHT }
fun whenIt(x: Int) = when { x > 0 -> Gravity.LEFT; else -> 0 }
fun str() = "a ${Gravity.LEFT} b $LEFT"
fun qualifiedCall() = Gravity.LEFT.toString()
fun gravityParam(Gravity: Holder) = Gravity.LEFT
class Holder { val LEFT = 1 }
enum class Edge { LEFT, RIGHT; fun pick() = LEFT }
class Member { val LEFT = 3; fun get() = LEFT }
class WithCompanion { companion object { val LEFT = 4 }; fun get() = LEFT }
class MyGravity : Gravity() { fun get() = RIGHT; fun get2() = LEFT }
typealias G2 = android.view.Gravity
fun viaTypealias() = G2.LEFT
fun labelled() = listOf(1).map lbl@{ Gravity.RIGHT }
fun destructure(p: Pair<Int, Int>): Int { val (LEFT, b) = p; return LEFT + b }
object Holder2 { val LEFT = 1; fun f() = LEFT }
fun catchIt() = try { 0 } catch (LEFT: Exception) { LEFT.hashCode() }
val anonSub = object : Gravity() { val x = RIGHT }
class FqSub : android.view.Gravity() { val y = RIGHT }
class Outer2 : Gravity() { class Nested { val z = RIGHT }; inner class Inner { val w = RIGHT } }
fun gravityLocal(): Int { val Gravity = Holder(); return Gravity.LEFT }
class HasGravityProp { val Gravity = Holder(); fun f() = Gravity.LEFT }
fun whenSubject(x: Int) = when (x) { LEFT -> 1; Gravity.RIGHT -> 2; else -> 3 }
