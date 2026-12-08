package test.pkg

import androidx.annotation.UiThread
import androidx.annotation.WorkerThread

class M {
    fun w2() {}
    @WorkerThread fun w3() {}
    @Suppress("ThreadConstraint") @WorkerThread fun supp() {}
    companion object {
        @WorkerThread fun cw() {}
    }
}

@WorkerThread fun M.w2() {}
@WorkerThread fun cw() {}

open class SBase {
    @WorkerThread fun sb() {}
}

class B2(val l: L, val m: M) : SBase() {
    @UiThread inline fun b1() { l.w() }
    @UiThread fun b2() { for (i in 0 until l.w()) { println(i) } }
    @UiThread fun b3() { super.sb(); this.sb(); sb() }
    @UiThread fun b4() { m.supp() }
    @UiThread fun b5() { m.w2() }
    @UiThread fun b6(x: Unknown) { x.w(); x.w3() }
    @UiThread fun <T : L> b7(t: T) { t.w() }
    @UiThread fun b8(x: Any) { if (x is L) x.w() }
    @UiThread fun b9(x: Any) { (x as L).w() }
    @[UiThread] fun b10() { l.w() }
    public @UiThread fun b11() { l.w() }
    /** Doc. */
    @UiThread
    fun b12() {
        l.w()
    }
    @UiThread operator fun invoke() { l.w() }
    @UiThread fun b13() { cw(); M.cw() }
    @UiThread fun b14() { this@B2.l.w() }
    @UiThread tailrec fun b15(n: Int): Int = if (n == 0) l.w() else b15(n - 1)
    @UiThread fun b16() = run { l.w() }
    @UiThread fun b17() { val x by lazy { l.w() }; println(x) }
    @UiThread fun b18() { l.apply { w() }.w() }
    @UiThread fun b19() { listOf(l).map(L::w) }
    @UiThread fun b20(f: (Int) -> Unit = { l.w() }) { f(1) }
}

class Gen<T>(val l: L) {
    @UiThread fun g(t: T) { l.w() }
}

@UiThread
sealed class Sealed(val l: L) {
    fun s() { l.w() }
    class Leaf(l: L) : Sealed(l) { fun leaf() { l.w() } }
}

@UiThread
fun interface FI {
    fun go(l: L)
}

@JvmInline
@UiThread
value class VC(val l: L) {
    fun v() { l.w() }
}

object Outer2 {
    class Mid {
        object Deep { val d = L().w() }
        companion object { val c = L().w() }
    }
}

val objLit = object { val p = L().w() }

enum class En2 {
    A {
        val q = L().w()
        override fun f() { L().w() }
    };
    abstract fun f()
}

object WithAccessors {
    val a: Int get() = L().w()
    var b: Int = 0
        set(v) { field = L().w() + v }
    val c: Int by lazy { L().w() }
    init { L().w() }
}

object Chained {
    val x = L().w().plus(L().w())
    val y = M().w3().let { M().w3() }
    val z: Int = L().w() ?: 0
}
