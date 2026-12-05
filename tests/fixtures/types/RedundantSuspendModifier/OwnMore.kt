package own.more

import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.CoroutineScope
import own.other.*

suspend fun m1() { otherSuspend() }
suspend fun m2() { otherPlain() }
suspend fun m3() { "a".otherExt() }
suspend fun m4() { "a".otherPlainExt() }
suspend fun m5(c: OtherClass) { c.member() }
suspend fun m6(c: OtherClass) { c.plainMember() }
suspend fun m7() { OtherClass.create() }
suspend fun m8() { OtherClass.plainCreate() }
suspend fun m9() { OtherObject.go() }
suspend fun m10() { OtherObject.stop() }
suspend fun m11() { OtherObject() }
suspend fun m12(f: OtherFace) { f.face() }
suspend fun m13(f: OtherFace) { f.plainFace() }
suspend fun m14(b: SuspendBlock) { b() }
suspend fun m15(b: PlainBlock) { b() }
suspend fun m16(c: OtherClass) { c.suspendCallback() }
suspend fun m17(c: OtherClass) { c.plainCallback() }
suspend fun m18(c: OtherClass) { c.mutable(1) }
suspend fun m19(s: SuspendInvoke) { s() }
suspend fun m20(s: SuspendIterable) { for (x in s) { } }
suspend fun m21(a: SuspendPlus, b: SuspendPlus) { a + b }
suspend fun m22(a: SuspendGet) { a[1] }
suspend fun m23(a: SuspendContains) { 1 in a }
suspend fun m24() { val x by SuspendDelegate() }
suspend fun m25(a: SuspendInc) { var b = a; b++ }
suspend fun m26(s: CoroutineScope) { s.launch { delay(1) } }
suspend fun m27(s: CoroutineScope) { s.launch { println(1) } }
suspend fun m28(f: suspend CoroutineScope.() -> Unit, s: CoroutineScope) { s.f() }
suspend fun <T> m29(f: suspend () -> T) = f()
suspend fun <T> m30(f: () -> T) = f()
suspend fun m31(f: suspend () -> Unit = { delay(1) }) { println(1) }
suspend fun m32(a: Int = 1, b: Int = a + 1) = b
suspend fun m33() { val delay = 1; println(delay) }
suspend fun m34() { val x = otherSuspend() }
suspend fun m35() { val x = otherPlain() }
suspend fun m36() { listOf(1).forEach { otherSuspend() } }
suspend fun m37() { listOf(1).forEach { otherPlain() } }
suspend fun m38() { listOf(1).map { it + 1 }.filter { it > 1 }.forEach { println(it) } }
suspend fun m39() { listOf(1).map { "a".otherExt() } }
suspend fun m40() { emptyList<Int>().first() }
suspend fun m41() { mapOf(1 to 2).forEach { (k, v) -> println(k + v) } }
suspend fun m42() { mapOf(1 to 2).getValue(1) }
suspend fun m43() { arrayOf(1)[0] }
suspend fun m44() { intArrayOf(1).forEachIndexed { i, v -> println(i + v) } }
suspend fun m45(s: String) { s.substring(1).trim().lowercase() }
suspend fun m46(s: String) { s.split(",").map { it.trim() } }
suspend fun m47(s: String?) { s?.length ?: 0 }
suspend fun m48(a: List<Int>?) { a?.forEach { println(it) } }
suspend fun m49() { java.io.File("x").readText() }
suspend fun m50() { Thread { println(1) }.start() }
suspend fun m51() { StringBuilder().append("a").append(1) }
suspend fun m52() { mutableListOf<Int>().add(1) }
suspend fun m53() { mutableMapOf<Int, Int>()[1] = 2 }
suspend fun m54(m: MutableMap<Int, Int>) { m[1] = 2; m[1] += 1; m[1]++ }
suspend fun m55() = try { otherPlain() } finally { println(1) }
suspend fun m56() = if (true) otherSuspend() else otherPlain()
suspend fun m57(x: Any) = when (x) { is String -> otherPlain(); else -> Unit }
suspend fun m58(x: Any) = when (x) { is String -> otherSuspend(); else -> Unit }
suspend fun m59(x: Int) = (1..x).map { it * 2 }
suspend fun m60(x: Int) = (1..x).forEach { println(it) }
suspend fun m61(x: Int) = x.toLong() + 1L
suspend fun m62(x: Double) = Math.sqrt(x)
suspend fun m63(x: Long) = x shl 1
suspend fun m64(x: Int) = x.coerceIn(1, 2)
suspend fun m65(x: Int) = "$x ${x + 1}"
suspend fun m66(x: Int) = x.toString().length
suspend fun m67(vararg x: String) = x.size
suspend fun m68(x: List<String>) = x.joinToString { it }
suspend fun m69(x: Int) = require(x > 0) { "x" }
suspend fun m70(x: Int?) = checkNotNull(x)
suspend fun m71() = error("x")
suspend fun m72() = TODO()
suspend fun m73(a: Any?) = a!!.toString()
suspend fun m74(x: List<Int>) = x.sortedBy { it }.firstOrNull()
suspend fun m75(x: List<Int>) = x.groupBy { it % 2 }.mapValues { it.value.size }
suspend fun m76(x: Sequence<Int>) = x.map { it }.toList()
suspend fun m77(x: Int) = x.takeIf { it > 1 }
suspend fun m78(x: Int) = x.let { it + 1 }
suspend fun m79(x: Int) = x.also { println(it) }
suspend fun m80(x: Int) = with(x) { this + 1 }
suspend fun m81(x: Int) = x.apply { println(this) }
suspend fun m82() = lazy { 1 }.value
suspend fun m83() = System.currentTimeMillis()
suspend fun m84() = kotlin.random.Random.nextInt()
suspend fun m85() = Pair(1, 2).first
suspend fun m86() = object : Runnable { override fun run() { println(1) } }
suspend fun m87() = Runnable { println(1) }
suspend fun m88() = Comparator<Int> { a, b -> a - b }
suspend fun m89() = { x: Int -> x + 1 }
suspend fun m90() = suspend { delay(1) }
