@file:Suppress("UNUSED_PARAMETER", "unused")
package test.pkg

import android.annotation.SuppressLint
import androidx.annotation.BinderThread
import androidx.annotation.UiThread
import androidx.annotation.WorkerThread as WT
import androidx.annotation.AnyThread
import test.other.FakeLeaves
import test.other.otherW
import test.other.realW

class Callers(val l: L) {
    // 1 fully-qualified annotation as context
    @androidx.annotation.UiThread fun a1() { l.w() }
    // 2 aliased-import annotation as context
    @WT fun a2() { l.u() }
    // 3 fake annotations from another package
    @UiThread fun a3(f: FakeLeaves) { f.w(); otherW() }
    @test.other.UiThread fun a4() { l.w() }
    // 4 real annotation via FQ in other package
    @UiThread fun a5() { realW() }
    // 5 overloads
    @UiThread fun a6() { l.ov("s"); l.ov(1) }
    // 6 generics
    @UiThread fun a7() { l.gen("x"); l.gen<Int>(1) }
    // 7 inline with lambda
    @UiThread fun a8() { l.inl { l.u() } }
    // 8 infix / operator / index
    @UiThread fun a9() { l inf 1; l + 1; l[0]; l.plus(2) }
    // 9 suspend
    @UiThread suspend fun a10() { l.susp() }
    // 10 named and trailing lambda
    @UiThread fun a11() { l.named(b = 2); l.trailing { } ; l.trailing() { } }
    // 11 property accessor callee
    @UiThread fun a12() { println(l.prop) }
    // 12 mixed / same-set callee
    @UiThread fun a13() { l.mixed(); l.sameSet() }
    @WT fun a14() { l.sameSet() }
    // 13 extension callee, nullable safe call
    @UiThread fun a15(n: L?) { l.extW(); n?.extW(); n?.w() }
    // 14 shadowing by a local function and a function of the same name elsewhere
    @UiThread fun a16() { fun w(): Int = 0; w() }
    @UiThread fun a17() { sameName(); test.other.sameName() }
    // 15 interface callee and override callee
    @UiThread fun a18(r: Repo, d: Derived, b: Base) { r.load(); d.bw(); b.bw() }
    // 16 callee in annotated class, unannotated
    @UiThread fun a19(c: WorkerClass) { c.implicitW() }
    // 17 typealias annotations
    @UiAlias fun a20() { l.w() }
    @UiThread fun a21(a: AliasLeaves) { a.aw() }
    // 18 meta-annotations
    @MyUi fun a22() { l.w() }
    @UiThread fun a23(m: MetaLeaves) { m.mw() }
    // 19 suppressions
    @Suppress("WrongThread") @UiThread fun a24() { l.w() }
    @SuppressLint("ThreadConstraint") @UiThread fun a25() { l.w() }
    @Suppress("StaticInitializerThreadConstraint") @UiThread fun a26() { l.w() }
    // 20 unresolved symbol
    @UiThread fun a27() { l.nope(); unknownFn() }
    // 21 nested calls
    @UiThread fun a28() { l.ov(l.w()) }
    // 22 condition / when subject / while
    @UiThread fun a29() { when (l.w()) { 1 -> {} } ; while (l.w() > 5) {} ; do { } while (l.w() > 9) }
    // 23 anonymous function and callable ref
    @UiThread fun a30() { val f = fun() { l.w() }; f(); val r = l::w; r() }
    // 24 binder context
    @BinderThread fun a31() { l.u(); l.w() }
    // 25 any-thread context
    @AnyThread fun a32() { l.u() }
    // 26 recursion / self
    @WT fun a33(): Int = a33()
    // 27 return with elvis and throw
    @UiThread fun a34(): Int { return l.w().takeIf { it > 0 } ?: throw IllegalStateException("${l.w()}") }
    // 28 local class
    @UiThread fun a35() { class Loc { fun g() { l.w() } }; Loc().g() }
    // 29 try-catch
    @UiThread fun a36() { try { l.w() } catch (e: Exception) { l.w() } }
    // 30 scope function
    @UiThread fun a37() { with(l) { w() } }
    // 31 extension caller with receiver this
    @UiThread fun L.a38() { this.w(); w() }
}

@UiThread
class OuterUi(val l: L) {
    class Nested { fun n(l: L) { l.w() } }
    inner class Inner { fun i() { l.w() } }
    private fun p() { l.w() }
    fun ext() { l.extW() }
    @MyWork fun meta() { l.u() }
    @WT fun own() { l.u() }
    companion object {
        fun co(l: L) { l.w() }
        @JvmStatic fun js(l: L) { l.w() }
    }
    object O { fun o(l: L) { l.w() } }
}

@Suppress("ThreadConstraint")
class SuppressedClass(val l: L) {
    @UiThread fun s() { l.w() }
}

@UiThread
interface UiIface {
    fun dflt(l: L) { l.w() }
    fun abs()
}

@UiThread
abstract class AbsUi {
    abstract fun ab()
    open fun op(l: L) { l.w() }
}

class Sub(val l: L) : AbsUi() {
    override fun ab() { l.w() }
}

object Statics {
    val s1 = L().w()
    val s2: Int = L().ov("x")
    @JvmField val s3 = L().w()
    lateinit var s4: String
    val s5 = L().prop
    val s6 = L().named(a = 3)
    val s7 = L() + 1
    val s8 = L().gen(1)
    @Suppress("StaticInitializerThreadConstraint") val s9 = L().w()
    val s10 = L().mixed()
    val s11 = L().sameSet()
    val s12 = FakeLeaves().w()
    val s13 = WorkerClass().implicitW()
    val s14 = AliasLeaves().aw()
    val s15 = MetaLeaves().mw()
    object Deeper { val d = L().w() }
}

interface WithCompanion {
    companion object {
        val ic = L().w()
    }
}

enum class En(val x: Int) {
    A(L().w());
    companion object { val ec = L().w() }
}

data object DataObj { val dd = L().w() }

val t1 = L().w()
val t2: Int = L().w()
    get() = field
val t3 = listOf(L().w(), L().u())
@Suppress("StaticInitializerThreadConstraint") val t4 = L().w()
val t5 = test.pkg.sameName()
val t6 = realW()
val t7 = otherW()
