package test.pkg

import android.annotation.SuppressLint
import android.view.View
import androidx.annotation.AnyThread
import androidx.annotation.BinderThread
import androidx.annotation.MainThread
import androidx.annotation.UiThread
import androidx.annotation.WorkerThread

class Leaves {
    @WorkerThread fun w(): Int = 1
    @UiThread fun u(): Int = 2
    @MainThread fun m() {}
    @BinderThread fun b() {}
    @AnyThread fun a() {}
    @UiThread @WorkerThread fun uw() {}
    open class Opn {
        @WorkerThread open fun ow() {}
    }
    companion object {
        @WorkerThread fun cw() {}
        @WorkerThread @JvmStatic fun sw() {}
    }
}

@WorkerThread fun topW() {}
@UiThread fun topU() {}

class Callers(val l: Leaves) {
    @UiThread fun c1() { l.w() }
    @UiThread fun c2() { l.w(); l.w() }
    @WorkerThread fun c3() { l.u(); l.m() }
    @MainThread fun c4() { l.u() }
    @UiThread fun c5() { l.m() }
    @BinderThread fun c6() { l.w() }
    @AnyThread fun c7() { l.w(); l.u(); l.b() }
    @UiThread fun c8() { l.a() }
    @WorkerThread fun c9() { l.b() }
    @UiThread fun c10() { println(l.w()) }
    @UiThread fun c11() { l.w().toString() }
    @UiThread fun c12() { val x = l.w() + 1; println(x) }
    @UiThread fun c13() { Leaves.cw() }
    @UiThread fun c14() { Leaves.sw() }
    @UiThread fun c15() { topW() }
    @UiThread fun c16(o: Leaves.Opn) { o.ow() }
    @UiThread fun c17() { l.uw() }
    @WorkerThread fun c18() { l.uw() }
    @UiThread fun c19() { listOf(1).forEach { l.w() } }
    @UiThread fun c20() { run { l.w() } }
    @UiThread fun c21() { Runnable { l.w() } }
    @UiThread fun c22() { Thread { l.w() }.start() }
    @UiThread fun c23() { l.apply { w() } }
    @UiThread fun c24() { fun local() { l.w() }; local() }
    @UiThread fun c25() { object : Runnable { override fun run() { l.w() } } }
    @UiThread fun c26() { if (l.w() > 0) l.w() }
    @UiThread fun c27() = l.w()
    @UiThread fun c28() { l.w(); topU(); l.w() }
    @UiThread @WorkerThread fun c29() { l.w() }
    @UiThread fun c30() { l.let { it.w() } }
    @UiThread fun c31(v: View) { v.invalidate() }
    @WorkerThread fun c32(v: View) { v.invalidate(); v.setVisibility(0) }
    @SuppressLint("WrongThread") @UiThread fun c33() { l.w() }
    @Suppress("ThreadConstraint") @UiThread fun c34() { l.w() }
    @SuppressLint("WrongThreadInterprocedural") @UiThread fun c35() { l.w() }
    @UiThread fun c36() { l?.w() }
    @UiThread fun c37() { this.l.w() }
    @UiThread fun c38() { try { l.w() } finally { } }
    @UiThread fun c39() { when { true -> l.w() } }
    @UiThread fun c40() { val f = { l.w() }; f() }
}

@UiThread
class UiClass(val l: Leaves) {
    fun d1() { l.w() }
    @WorkerThread fun d2() { l.w() }
    @WorkerThread fun d3() { l.u() }
    companion object {
        fun d4(l: Leaves) { l.w() }
    }
    init { l.w() }
    constructor(l: Leaves, x: Int) : this(l) { l.w() }
    val p: Int get() = l.w()
    val q = l.w()
}

open class OpenCaller(val l: Leaves) {
    open fun e1() { l.w() }
    fun e2() { l.w() }
}

class Statics {
    companion object {
        val s1 = Leaves().w()
        init { Leaves().u() }
    }
}

object Obj {
    val s2 = Leaves().w()
    init { topU() }
}

val top1 = Leaves().w()
