package test.pkg

import androidx.annotation.AnyThread
import androidx.annotation.BinderThread
import androidx.annotation.MainThread
import androidx.annotation.UiThread
import androidx.annotation.WorkerThread

interface Api {
    @WorkerThread fun iw()
    @WorkerThread fun dw() {}
}

abstract class Base {
    @WorkerThread abstract fun aw()
    @WorkerThread open fun bw() {}
    @UiThread open fun bu() {}
}

class Impl : Base() {
    override fun aw() {}
    override fun bw() {}
    @UiThread override fun bu() { super.bu(); bw(); super.bw() }
}

class Lib {
    @WorkerThread fun wl(f: () -> Unit) { f() }
    @WorkerThread fun wx(x: Int = 0, y: Int = 1): Int = x + y
    @WorkerThread inline fun il() {}
    @WorkerThread suspend fun sp() {}
    @WorkerThread fun <T> gen(t: T): T = t
    @WorkerThread infix fun inf(o: Int): Int = o
    @WorkerThread operator fun plus(o: Int): Int = o
    @WorkerThread operator fun invoke() {}
    @WorkerThread fun self(): Lib = this
    @WorkerThread constructor()
    @UiThread fun u() {}
}

@WorkerThread fun Lib.ext() {}

object Single {
    @WorkerThread fun ow() {}
}

@UiThread
object UiObj {
    fun f(l: Lib) { l.wx() }
}

@UiThread
class Outer {
    inner class Inner { fun g(l: Lib) { l.wx() } }
    class Nested { fun h(l: Lib) { l.wx() } }
    fun k(l: Lib) { l.wx() }
    private fun pk(l: Lib) { l.wx() }
}

@UiThread
interface UiIface {
    fun dm(l: Lib) { l.wx() }
}

@UiThread
abstract class UiAbs {
    open fun om(l: Lib) { l.wx() }
}

class Calls(val l: Lib, val a: Api, val b: Base) {
    @UiThread fun f1() { a.iw() }
    @UiThread fun f2() { a.dw() }
    @UiThread fun f3() { b.aw(); b.bw() }
    @UiThread fun f4() { l.wl { } }
    @UiThread fun f5() { l.wl(::f1) }
    @UiThread fun f6() { l.wx(y = 2) }
    @UiThread fun f7() { l.il() }
    @UiThread suspend fun f8() { l.sp() }
    @UiThread fun f9() { l.gen("x") }
    @UiThread fun f10() { l inf 1 }
    @UiThread fun f11() { l + 1 }
    @UiThread fun f12() { l() }
    @UiThread fun f13() { l.ext() }
    @UiThread fun f14() { Single.ow() }
    @UiThread fun f15() { Lib() }
    @UiThread fun f16() { l.self().self() }
    @UiThread fun f17() { l.wl { l.u() } }
    @MainThread fun f18() { l.wx() }
    @AnyThread fun f19() { l.u() }
    @BinderThread fun f20() { l.u() }
    @androidx.annotation.WorkerThread fun f21() { l.u() }
    @UiThread fun f22() { l.wx(l.wx()) }
    @UiThread private fun f23() { l.wx() }
    @UiThread fun f24() { return l.wx().let { } }
    @UiThread fun f25() { val r = Runnable { }; r.run(); l.wx() }
    @UiThread fun f26() { for (i in 0..1) l.wx() }
    @UiThread fun f27() { while (false) { l.wx() } }
    @UiThread fun f28() { l.wx(); throw Exception() }
    @UiThread fun f29() { (l).wx() }
    @UiThread fun f30() { l.wx()!!.toString() }
}

class StaticInits {
    companion object {
        val s1 = Lib().u()
        val s2 = Lib().self().wx()
        val s3: Int get() = Lib().self().wx()
        init { Lib().self().wx() }
        val s4 by lazy { Lib().self().wx() }
        @JvmStatic val s5 = Lib().self().wx()
        const val C = 1
        val s6 = Single.ow()
        val s7 = listOf(1).map { Lib().self().wx() }
    }
}

object ObjInit {
    init { Single.ow() }
    val o1 = Single.ow()
    val o2 = Single.ow()
}

val t1 = Single.ow()
val t2 = run { Single.ow() }
val t3 get() = Single.ow()
