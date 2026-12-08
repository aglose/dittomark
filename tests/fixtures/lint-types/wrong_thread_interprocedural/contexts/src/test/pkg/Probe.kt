package test.pkg

import android.content.Context
import android.view.View
import androidx.annotation.AnyThread
import androidx.annotation.MainThread
import androidx.annotation.UiThread
import androidx.annotation.WorkerThread

class PL {
    @WorkerThread fun w(): Int = 1
    @UiThread fun u(): Int = 2
}

@WorkerThread class WorkCls
class WorkCtor @WorkerThread constructor()

@UiThread
class UiCls(val l: PL) {
    val g: Int get() = l.w()
    val h = l.w()
    init { l.w() }
    constructor(x: Int, l: PL) : this(l) { l.w() }
    fun pd(x: Int = l.w()) {}
    fun lf() { fun inner() { l.w() }; inner() }
    fun lam() { listOf(1).forEach { l.w() } }
    fun anon() { object : Runnable { override fun run() { l.w() } }.run() }
    fun PL.ext() { w() }
    fun ctors() { WorkCls(); WorkCtor() }
    fun multi() { l.w(); l.w() }
    fun nested() { l.w().plus(l.w()) }
}

class GetOnly(val l: PL) {
    @get:UiThread val gg: Int get() = l.w()
    val g2: Int @UiThread get() = l.w()
}

@UiThread interface UiIface2 {
    fun abs()
}

class ImplIface(val l: PL) : UiIface2 {
    fun f() { l.w() }
    override fun abs() { l.w() }
}

interface I1 { @WorkerThread fun m() }
interface I2 { @UiThread fun m() }
class Both : I1, I2 { override fun m() {} }

abstract class AbsW { @WorkerThread abstract fun m() }
class Ov : AbsW(), I2 { override fun m() {} }

class Callers2(val l: PL) {
    @UiThread fun cb(b: Both) { b.m() }
    @WorkerThread fun cb2(b: Both) { b.m() }
    @UiThread fun ov(o: Ov) { o.m() }
    @UiThread @WorkerThread fun two() { l.w(); l.u() }
    @MainThread @UiThread fun two2() { l.w() }
    @AnyThread fun any() { l.w(); l.u() }
    @WorkerThread fun views(v: View) { v.post {}; v.invalidate(); v.postInvalidate(); v.requestLayout() }
}

@UiThread
enum class UiEnum {
    A { override fun f(l: PL) { l.w() } };
    abstract fun f(l: PL)
    fun g(l: PL) { l.w() }
}

@UiThread
class Outer3(val l: PL) {
    inner class Inn { fun i() { l.w() } }
    companion object { fun c(l: PL) { l.w() } }
}

class MyView(c: Context) : View(c) {
    fun fg(l: PL) { l.w() }
    @WorkerThread fun bg() { invalidate(); post {} }
}

open class UiBase(val l: PL) { }
@UiThread open class UiBase2(val l: PL)
class Deep(l: PL) : UiBase2(l) { fun d() { l.w() } }
class Deeper(l: PL) : Mid(l) { fun d() { l.w() } }
open class Mid(l: PL) : UiBase2(l)

object TopObj {
    @UiThread @JvmStatic fun js(l: PL) { l.w() }
}

@UiThread fun topU(l: PL) { l.w() }
@WorkerThread fun topW() {}
@UiThread fun callsTop() { topW() }
