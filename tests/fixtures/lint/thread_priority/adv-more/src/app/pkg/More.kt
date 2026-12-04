package app.pkg

import android.os.HandlerThread
import android.os.Process

val TOPV = 30
val withGetter: Int get() = 31
val lazyV by lazy { 32 }

class Members(var ctorVar: Int = 33, val ctorVal: Int = 34, plain: Int = 35) {
    var memberVar = 36
    val memberVal = 37
    fun g(param: Int = 38) {
        Process.setThreadPriority(ctorVar)
        Process.setThreadPriority(memberVar)
        Process.setThreadPriority(this.memberVar)
        Process.setThreadPriority(this.ctorVal)
        Process.setThreadPriority(param)
        Process.setThreadPriority(withGetter)
        Process.setThreadPriority(lazyV)
    }
}

object Obj {
    val inObj = 39
    fun g() {
        Process.setThreadPriority(inObj)
        Process.setThreadPriority(Obj.inObj)
    }
}

fun flow(b: Boolean, list: List<Int>) {
    val TOPV = 3
    Process.setThreadPriority(TOPV)
    val local = 40
    Process.setThreadPriority(if (local > 0) local else 0)
    Process.setThreadPriority(if (TOPV > 0) 41 else 0)
    when {
        local > 0 -> Process.setThreadPriority(local)
    }
    if (b) {
        val inner = 42
        if (inner == 42) Process.setThreadPriority(inner)
    }
    var looped = 43
    for (x in list) {
        looped = x
    }
    Process.setThreadPriority(looped)
    var reassigned = 1
    reassigned = 44
    Process.setThreadPriority(reassigned)
    var plusEq = 45
    plusEq += 1
    Process.setThreadPriority(plusEq)
    var lambdaW = 46
    list.forEach { lambdaW = it }
    Process.setThreadPriority(lambdaW)
    for (i in 0..1) {
        Process.setThreadPriority(i)
    }
    list.forEach { Process.setThreadPriority(it) }
    val p = Process.THREAD_PRIORITY_BACKGROUND
    Thread.currentThread().priority = p
    val q = Thread.MAX_PRIORITY
    Process.setThreadPriority(q)
    val ht = HandlerThread.MAX_PRIORITY
    Process.setThreadPriority(ht)
    val chained = p
    Thread.currentThread().priority = chained
    Process.setThreadPriority('a'.toInt())
    Process.setThreadPriority((50.0 / 2).toInt())
    Process.setThreadPriority(if ('a' < 'b') 47 else 0)
    Process.setThreadPriority(25 as Int?)
    Process.setThreadPriority(TOPV.toInt())
    Process.setThreadPriority(Process.THREAD_PRIORITY_LOWEST.plus(1))
    Process.setThreadPriority(MyHT.MAX_PRIORITY)
}

open class A1 : Thread()
class A2 : A1() {
    fun g() {
        priority = 11
    }
}

open class H1 : HandlerThread("x")
class H2 : H1() {
    val p = MAX_PRIORITY
    val q = MAX_PRIORITY?.toString()
    val r = "$MIN_PRIORITY"
}

class MyHT : HandlerThread("x")

fun subs() {
    A2().priority = 12
    A2().setPriority(13)
}

var Thread.ext: Int
    get() = 0
    set(v) {
        priority = 14
    }

class Sec : Thread {
    constructor() : super() {
        priority = 15
    }
}

val o = object : Thread() {
    init {
        priority = 16
    }
}
