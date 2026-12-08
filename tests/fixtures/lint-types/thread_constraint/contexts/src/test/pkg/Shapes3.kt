package test.pkg

import androidx.annotation.AnyThread
import androidx.annotation.MainThread
import androidx.annotation.UiThread
import androidx.annotation.WorkerThread

class W {
    @WorkerThread fun w(): Int = 1
    @UiThread fun u(): Int = 2
    @AnyThread fun a(): Int = 3
    @WorkerThread fun lam(f: () -> Unit): Int { f(); return 0 }
}

open class P {
    @WorkerThread open fun pw() {}
}

class Q : P() {
    @UiThread override fun pw() {}
}

@UiThread
object AnnObj {
    val x = W().w()
    val y = W().u()
}

class Host {
    @UiThread
    companion object {
        val z = W().w()
        fun hc() { W().w() }
    }
    object Inner {
        val i = W().w()
    }
}

@UiThread fun W.extCaller() { w() }
@MainThread @UiThread fun both(w: W) { w.w() }
@UiThread fun tmpl(w: W) { println("${w.w()}") }
@UiThread fun dflt(w: W, x: Int = w.w()) { println(x) }
@UiThread fun viaBase(p: P) { p.pw() }
@UiThread fun nestedArgs(w: W) { listOf(w.w(), w.u()) }
@UiThread fun withLambda(w: W) { w.lam { } }
@UiThread fun elvis(w: W?) { w?.w() ?: w!!.w() }
@UiThread fun assign(w: W) { var x = 0; x = w.w(); x += w.w(); println(x) }
@UiThread fun anyCall(w: W) { w.a() }
@UiThread fun labeled(w: W) { run lbl@{ return@lbl }; w.w() }
@UiThread fun ret(w: W): Int { return w.w() }
@UiThread fun cast(w: W) { (w.w() as Any).toString() }

enum class E {
    A, B;
    @UiThread fun ec(w: W) { w.w() }
}

@UiThread
enum class E2 {
    A;
    fun ec2(w: W) { w.w() }
}

@UiThread
data class D(val w: W) {
    fun dc() { w.w() }
}

object Inits {
    val a1 = listOf(W().w())
    val a2 = if (true) W().w() else 0
    val a3: Int
    init { a3 = 1 }
    private val a4 = W().a()
    val a5 = W().lam { }
    var a6 = W().w()
}

val top2 = "${W().w()}"
private val top3 = W().w()
val top4 by lazy { W().w() }

class Plain {
    val m = W().w()
    object O2 { val n = W().w() }
}
