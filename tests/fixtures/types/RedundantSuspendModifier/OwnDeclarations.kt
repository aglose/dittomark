package own.decls

import kotlinx.coroutines.async
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.*
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.withLock

suspend fun delayed() { delay(1) }
fun plain(): Int = 1

// --- which functions are looked at -----------------------------------------------------
suspend fun t1() { println("x") }
suspend fun t2() = 1
suspend fun t3(): Int = plain()
suspend fun t4() = plain().toString()
private suspend fun t5() { println("x") }
internal suspend inline fun t6(block: () -> Unit) { block() }
private suspend inline fun <T> t7(block: () -> T): Result<T> = try { Result.success(block()) } catch (e: Exception) { Result.failure(e) }
suspend fun String.t8() = length
suspend fun <T> List<T>.t9() = size
suspend fun t10(a: Int = plain()) = a
tailrec suspend fun t11(n: Int): Int = if (n == 0) 0 else t11(n - 1)
suspend fun t12(): Unit = TODO()
suspend fun t13(): Nothing = throw IllegalStateException()
suspend fun t14() {}
suspend fun t15() = Unit
suspend fun t16(x: suspend () -> Unit) { println(x) }
suspend fun t17(x: suspend () -> Unit) { x() }
suspend fun t18(x: (suspend () -> Unit)?) { x?.invoke() }
suspend fun t19(x: suspend () -> Unit) { x.invoke() }
suspend fun t20(x: () -> Unit) { x() }
suspend fun t21(x: () -> Unit) { x.invoke() }
suspend fun t22(x: suspend Int.() -> Unit) { 1.x() }
suspend fun t23(x: Int.() -> Unit) { 1.x() }
suspend fun t24(x: (Int) -> Int) = x(1)
suspend fun t25() { delayed() }
suspend fun t26() { ::delayed }
suspend fun t27() { ::plain }
suspend fun t28() { val f = ::plain; f() }
suspend fun t29() { listOf(1).forEach { delay(1) } }
suspend fun t30() { listOf(1).forEach { println(it) } }
suspend fun t31() { run { delay(1) } }
suspend fun t32() { run { println(1) } }
suspend fun t33() { kotlin.coroutines.coroutineContext }
suspend fun t34() = kotlin.coroutines.coroutineContext
suspend fun t35() = kotlinx.coroutines.currentCoroutineContext()
suspend fun t36() { lazy { delayed() } }
suspend fun t37() { val f: suspend () -> Unit = { delay(1) } }
suspend fun t38() { val f: suspend () -> Unit = { println(1) } }
suspend fun t39() { val f = suspend { delay(1) } }
suspend fun t40() { object { suspend fun inner() { delay(1) } } }
suspend fun t41() { class Local { suspend fun inner() { delay(1) } } }
suspend fun t42() { class Local { fun inner() { println(1) } } }
suspend fun t43() { fun local43() { println(1) }; local43() }
suspend fun t44() { suspend fun local44() { delay(1) }; local44() }
suspend fun t45() { suspend fun local45() { println(1) }; local45() }
suspend fun t46() { suspend fun local46() { println(1) }; }
suspend fun t47() { val x = unknownCall() }
suspend fun t48() { println(unknownValue) }
suspend fun t49() = sequence { yield(1) }
suspend fun t50() = sequence<Int> { }
suspend fun t51() = kotlinx.coroutines.flow.flow<Int> { emit(1) }
suspend fun t52() = kotlinx.coroutines.flow.flowOf(1)
suspend fun t53() { kotlinx.coroutines.flow.flowOf(1).collect { } }
suspend fun t54() { kotlinx.coroutines.flow.flowOf(1).map { it }.toList() }
suspend fun t55() { kotlinx.coroutines.flow.flowOf(1).map { it } }
suspend fun t56() = kotlinx.coroutines.runBlocking { 1 }
suspend fun t57() = kotlinx.coroutines.coroutineScope { 1 }
suspend fun t58() = kotlinx.coroutines.withContext(kotlinx.coroutines.Dispatchers.IO) { 1 }
suspend fun t59(s: kotlinx.coroutines.CoroutineScope) { s.launch { delay(1) } }
suspend fun t60(s: kotlinx.coroutines.CoroutineScope) = s.async { 1 }
suspend fun t61(d: kotlinx.coroutines.Deferred<Int>) = d.await()
suspend fun t62(d: kotlinx.coroutines.Deferred<Int>) = d.isCompleted
suspend fun t63(d: kotlinx.coroutines.Job) = d.join()
suspend fun t64(d: kotlinx.coroutines.Job) = d.cancel()
suspend fun t65(c: kotlinx.coroutines.channels.Channel<Int>) { c.send(1) }
suspend fun t66(c: kotlinx.coroutines.channels.Channel<Int>) { c.trySend(1) }
suspend fun t67(c: kotlinx.coroutines.channels.Channel<Int>) { for (x in c) { } }
suspend fun t68(c: kotlinx.coroutines.channels.Channel<Int>) = c.receive()
suspend fun t69(m: kotlinx.coroutines.sync.Mutex) { m.withLock { } }
suspend fun t70(m: kotlinx.coroutines.sync.Mutex) { m.tryLock() }
suspend fun t71() { Thread.sleep(1) }
suspend fun t72() = Result.success(1)
suspend fun t73() = IllegalStateException("x")
suspend fun t74(l: List<Int>) { for (x in l) { println(x) } }
suspend fun t75(l: Map<Int, Int>) { for ((k, v) in l) { println(k + v) } }
suspend fun t76() { for (i in 1..3) { println(i) } }
suspend fun t77(s: String) { for (c in s) { println(c) } }
suspend fun t78(s: Sequence<Int>) { for (c in s) { println(c) } }
suspend fun t79(a: Array<Int>) { for (c in a) { println(c) } }
suspend fun t80(a: IntArray) { for (c in a) { println(c) } }
suspend fun t81(a: List<Int>) { for ((i, c) in a.withIndex()) { println(i) } }
suspend fun t82(a: List<Int>) = a[0]
suspend fun t83(a: MutableList<Int>) { a[0] = 1 }
suspend fun t84(a: MutableList<Int>) { a[0] += 1 }
suspend fun t85(a: Map<String, Int>) = a["x"]
suspend fun t86(a: IntArray) { a[0]++ }
suspend fun t87(a: Int, b: Int) = a + b
suspend fun t88(a: String, b: String) = a + b
suspend fun t89(a: Int) = a in 1..3
suspend fun t90(a: List<Int>) = 1 in a
suspend fun t91(a: Int) = a until 3
suspend fun t92(a: Int) = a to 3
suspend fun t93(a: Int) = -a
suspend fun t94(a: Boolean) = !a
suspend fun t95(a: Int): Int { var b = a; b++; b += 1; return b }
suspend fun t96(a: Int) = a < 3 && a >= 1 || a == 2
suspend fun t97(a: String?) = a ?: "x"
suspend fun t98(a: Int, b: Long) = a + b
suspend fun t99(a: Any) = a as? String
suspend fun t100(a: Any) = when (a) { is String -> 1; in listOf(1) -> 2; else -> 3 }
suspend fun t101(a: Int) = when { a in 1..2 -> 1; else -> 2 }
suspend fun t102() { val x by lazy { 1 } }
suspend fun t103() { val x: Int by lazy { 1 }; println(x) }
suspend fun t104(vararg a: Int) = a.sum()
suspend fun t105(a: Any?) = a.toString()
suspend fun t106(a: Any?) = a.hashCode()
suspend fun t107(a: Comparable<Int>) = a < 1
suspend fun t108() = intArrayOf(1)[0]
suspend fun t109() { println(1.0 / 2) }
suspend fun t110() { println(1 % 2) }
