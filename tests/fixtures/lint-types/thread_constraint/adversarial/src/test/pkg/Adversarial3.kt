package test.pkg

import androidx.annotation.UiThread
import androidx.annotation.WorkerThread

class Deleg(r: Repo) : Repo by r

interface Repo2 {
    @WorkerThread fun load2(): Int = 0
}

class Impl2 : Repo2

class DelegCalls(val d: Deleg, val i: Impl2) {
    @UiThread fun dc1() { d.load() }
    @UiThread fun dc2() { i.load2() }
}

@UiThread
class MetaCtx(val l: L) {
    @MyWork fun f() { l.w() }
    @MyUi fun g() { l.u() }
}

@UiThread
object StaticObj {
    @JvmStatic fun js(l: L) { l.w() }
    @kotlin.jvm.JvmStatic fun js2(l: L) { l.w() }
    fun plain(l: L) { l.w() }
}

class Props(val l: L) {
    val fnProp: () -> Int = { 1 }
    @UiThread fun p1() { fnProp() }
    @UiThread fun p2() { l.`w`() }
}

class LocalVals(val l: L) {
    @UiThread fun v1() {
        val a = l.w()
        var b: Int
        b = if (a > 0) l.w() else 0
        println(b)
    }
}

object PrivStatics {
    private val ps = L().w()
    @JvmStatic val pj = L().w()
    val ifs = if (System.currentTimeMillis() > 0) L().w() else 0
    val tr = try { L().w() } catch (e: Exception) { 0 }
}

private val topPriv = L().w()
internal val topInt = L().u()
var topVar = L().w()

@Suppress("ThreadConstraint") val supTc = L().w()
@Suppress("WrongThread") val supWt = L().w()
@Suppress("all") val supAll = L().w()

class SupAll(val l: L) {
    @Suppress("all") @UiThread fun sa() { l.w() }
    @Suppress("StaticInitializerThreadConstraint", "WrongThreadInterprocedural") @UiThread fun sb() { l.w() }
}
