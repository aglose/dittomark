package own1

import java.lang.Thread.sleep
import java.util.concurrent.TimeUnit
import kotlin.concurrent.thread
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.GlobalScope
import kotlinx.coroutines.async
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.flow.flow
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.supervisorScope
import kotlinx.coroutines.withContext

class Sleeper {
    suspend fun member() {
        sleep(10)
        java.lang.Thread.sleep(10)
        Thread.sleep(10)
        TimeUnit.SECONDS.sleep(1)
    }

    fun notSuspend() {
        sleep(10)
        Thread.sleep(10)
    }

    suspend fun lambdas(list: List<Int>) {
        list.forEach { Thread.sleep(1) }
        list.map { Thread.sleep(1) }
        list.filter { Thread.sleep(1); true }
        list.let { Thread.sleep(1) }
        list.run { Thread.sleep(1) }
        with(list) { Thread.sleep(1) }
        list.apply { Thread.sleep(1) }
        list.also { Thread.sleep(1) }
        repeat(3) { Thread.sleep(1) }
        list.forEachIndexed { _, _ -> Thread.sleep(1) }
        list.any { Thread.sleep(1); true }
        list.fold(0) { a, b -> Thread.sleep(1); a + b }
        synchronized(this) { Thread.sleep(1) }
        runCatching { Thread.sleep(1) }
        buildString { Thread.sleep(1) }
        list.sortedBy { Thread.sleep(1); it }
        lazy { Thread.sleep(1) }
        thread { Thread.sleep(1) }
        Runnable { Thread.sleep(1) }
        object : Runnable {
            override fun run() {
                Thread.sleep(1)
            }
        }
    }

    suspend fun coroutines(scope: CoroutineScope) {
        scope.launch { Thread.sleep(1) }
        scope.async { Thread.sleep(1) }
        GlobalScope.launch(Dispatchers.IO) { Thread.sleep(1) }
        withContext(Dispatchers.IO) { Thread.sleep(1) }
        coroutineScope { Thread.sleep(1) }
        supervisorScope { Thread.sleep(1) }
        runBlocking { Thread.sleep(1) }
        flow<Int> { Thread.sleep(1) }
        scope.launch {
            val r = run { Thread.sleep(1) }
            listOf(1).forEach {
                Thread.sleep(1)
            }
        }
    }

    fun notSuspendCoroutines(scope: CoroutineScope) {
        scope.launch {
            Thread.sleep(1)
        }
        runBlocking { Thread.sleep(1) }
        thread { Thread.sleep(1) }
    }
}

fun suspendLambda() {
    val a: suspend () -> Unit = { Thread.sleep(1) }
    val b: suspend CoroutineScope.() -> Unit = { Thread.sleep(1) }
    val c: (suspend () -> Unit)? = { Thread.sleep(1) }
    val d = suspend { Thread.sleep(1) }
    val e = { Thread.sleep(1) }
    val f: () -> Unit = { Thread.sleep(1) }
}

suspend fun mixed(list: List<Int>) {
    val g: () -> Unit = { Thread.sleep(1) }
    list.forEach {
        val h: () -> Unit = { Thread.sleep(1) }
        val i: suspend () -> Unit = { Thread.sleep(1) }
    }
    fun local() {
        Thread.sleep(1)
    }
    suspend fun localSuspend() {
        Thread.sleep(1)
    }
}

interface Api {
    suspend fun call(): Unit = Thread.sleep(1)
    fun other(): Unit = Thread.sleep(1)
}

suspend fun expressionBody() = Thread.sleep(1)
suspend fun refs(list: List<Long>) {
    list.forEach(Thread::sleep)
    list.map(java.lang.Thread::sleep)
    val x: (Long) -> Unit = Thread::sleep
    run(::println)
}

inline fun inlineFun(block: () -> Unit) = block()
inline fun inlineNoinline(noinline block: () -> Unit) = block()
inline fun inlineCross(crossinline block: () -> Unit) = block()
fun plainFun(block: () -> Unit) = block()
suspend fun suspendFun(block: suspend () -> Unit) = block()
inline fun inlineSuspend(block: suspend () -> Unit) = Unit
inline fun inlineSuspendNoinline(noinline block: suspend () -> Unit) = Unit
inline fun inlineSuspendCross(crossinline block: suspend () -> Unit) = Unit
fun overloaded(block: () -> Unit) {}
fun overloaded(block: suspend () -> Unit) {}

suspend fun custom() {
    inlineFun { Thread.sleep(1) }
    inlineNoinline { Thread.sleep(1) }
    inlineCross { Thread.sleep(1) }
    plainFun { Thread.sleep(1) }
    suspendFun { Thread.sleep(1) }
    inlineSuspend { Thread.sleep(1) }
    inlineSuspendNoinline { Thread.sleep(1) }
    inlineSuspendCross { Thread.sleep(1) }
    overloaded { Thread.sleep(1) }
    plainFun(block = { Thread.sleep(1) })
    plainFun(block = ({ Thread.sleep(1) }))
    suspendFun(({ Thread.sleep(1) }))
}

fun notSuspendCustom() {
    inlineFun { Thread.sleep(1) }
    inlineNoinline { Thread.sleep(1) }
    inlineSuspend { Thread.sleep(1) }
    inlineSuspendNoinline { Thread.sleep(1) }
    inlineSuspendCross { Thread.sleep(1) }
    suspendFun { Thread.sleep(1) }
}

class Annotated {
    @Suppress("SleepInsteadOfDelay")
    suspend fun suppressed() {
        Thread.sleep(1)
    }
    suspend fun inner() {
        @Suppress("SleepInsteadOfDelay")
        Thread.sleep(1)
    }
}
