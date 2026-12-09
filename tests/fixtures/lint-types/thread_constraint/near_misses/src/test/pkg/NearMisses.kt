@file:Suppress("UNUSED_PARAMETER", "unused")

package test.pkg

import android.annotation.SuppressLint
import androidx.annotation.AnyThread
import androidx.annotation.BinderThread
import androidx.annotation.MainThread
import androidx.annotation.UiThread
import androidx.annotation.WorkerThread

@Target(AnnotationTarget.FUNCTION, AnnotationTarget.CLASS)
annotation class MyThread

@UiThread
@Target(AnnotationTarget.FUNCTION, AnnotationTarget.CLASS)
annotation class MetaUi

class N {
    @WorkerThread fun w(): Int = 1
    @UiThread fun u(): Int = 2
    @MainThread fun m(): Int = 3
    @AnyThread fun a(): Int = 4
    @BinderThread fun b(): Int = 5
    @MetaUi fun meta(): Int = 6
    @WorkerThread fun o(x: Int): Int = x
    @UiThread fun o(s: String): Int = 0
    fun plain(): Int = 7
}

class Box<T>(val t: T) {
    @WorkerThread fun bw(): T = t
}

@UiThread
class UiHost(val n: N) {
    @WorkerThread fun ok1() { n.w() }
    @AnyThread fun bad1() { n.w() }
    fun ok2() { n.u(); n.m(); n.a() }
    inner class In { fun ok3() { n.w() } }
    class Ne { fun ok4(n: N) { n.w() } }
    companion object {
        @JvmStatic fun ok5(n: N) { n.w() }
        fun ok6(n: N) { n.w() }
    }
    fun ok7() { n.plain() }
    fun bad2(b: Box<String>) { b.bw() }
}

class Callers(val n: N) {
    @UiThread fun ok8() { n.u(); n.m(); n.a() }
    @MainThread fun ok9() { n.u() }
    @WorkerThread fun ok10() { n.w(); n.a() }
    @BinderThread fun ok11() { n.b(); n.a() }
    @MyThread fun ok12() { n.w() }
    @MetaUi fun ok13() { n.w() }
    @UiThread fun ok14() { n.meta() }
    @UiThread fun bad3() { n.o(1); n.o("") }
    fun ok15() { n.w(); n.u() }
    @UiThread fun ok16() { Thread { n.w() }.start() }
    @UiThread fun ok17() { object : Runnable { override fun run() { n.w() } }.run() }
    @SuppressLint("WrongThread") @UiThread fun ok18() { n.w() }
    @Suppress("WrongThreadInterprocedural") @UiThread fun ok19() { n.w() }
    @SuppressLint("ThreadConstraint") @UiThread fun ok20() { n.w() }
    @UiThread fun ok21(): Lazy<Int> = lazy { n.w() }
    @UiThread fun bad4() { val f = n.w(); val g by lazy { n.w() }; println(f + g) }
}

object Statics {
    val s1 = N().a()
    val s2 = N().plain()
    val s3 get() = N().w()
    val s4 by lazy { N().w() }
    init { N().w() }
    @SuppressLint("StaticInitializerThreadConstraint") val s5 = N().w()
    val s6 = object { val x = N().w() }
    val s7 = N().w()
}

class NotStatic(val n: N) {
    val p1 = n.w()
    init { n.u() }
    companion object Named {
        val p2 = N().u()
    }
}

interface WithCompanion {
    companion object {
        val p3 = N().b()
    }
}

enum class En {
    X;
    companion object {
        val p4 = N().w()
    }
}
