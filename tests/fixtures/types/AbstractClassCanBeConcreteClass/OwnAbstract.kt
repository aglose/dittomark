package own.abstracts

import java.io.Closeable
import java.io.InputStream
import java.util.AbstractList

// --- libraries -------------------------------------------------------------------------
abstract class L1 : List<Int> { fun x() {} }
abstract class L2 : Comparable<L2> { fun x() {} }
abstract class L3 : Comparable<L3> { override fun compareTo(other: L3) = 0; fun x() {} }
abstract class L4 : Runnable { fun x() {} }
abstract class L5 : Runnable { override fun run() {}; fun x() {} }
abstract class L6 : Iterator<Int> { fun x() {} }
abstract class L7 : CharSequence { fun x() {} }
abstract class L8 : Iterable<Int> { fun x() {} }
abstract class L9 : Closeable { fun x() {} }
abstract class L10 : Closeable { override fun close() {}; fun x() {} }
abstract class L11 : AutoCloseable { fun x() {} }
abstract class L12 : Comparator<Int> { fun x() {} }
abstract class L13 : Comparator<Int> { override fun compare(a: Int, b: Int) = 0; fun x() {} }
abstract class L14 : Thread() { fun x() {} }
abstract class L15 : AbstractList<Int>() { fun x() {} }
abstract class L16 : kotlin.collections.AbstractList<Int>() { fun x() {} }
abstract class L17 : Exception() { fun x() {} }
abstract class L18 : Number() { fun x() {} }
abstract class L19 : InputStream() { fun x() {} }
abstract class L20 : InputStream() { override fun read() = 0; fun x() {} }
abstract class L21 : () -> Unit { fun x() {} }
abstract class L22 : (Int) -> Int { override fun invoke(p1: Int) = p1; fun x() {} }
abstract class L23 : Any() { fun x() {} }
abstract class L24 : Cloneable { fun x() {} }
abstract class L25 : java.io.Serializable { fun x() {} }
abstract class L26 : Map<String, Int> { fun x() {} }
abstract class L27 : kotlin.collections.AbstractMap<String, Int>() { fun x() {} }
abstract class L28 : java.util.function.Supplier<Int> { fun x() {} }
abstract class L29 : java.util.function.Supplier<Int> { override fun get() = 1; fun x() {} }

// --- own supertypes --------------------------------------------------------------------
interface I1 { fun a() }
interface I2 : I1 { override fun a() {} }
interface I3 : I1 { fun b() }
interface I4 { val p: Int }
interface I5 { val p: Int get() = 1 }
interface I6 { fun d() {}; fun e() = 1 }
interface I7 { fun <T> g(x: T) }
interface I8<T> { fun f(x: T); fun h(x: List<T>) }
interface I9 { fun o(x: Int); fun o(x: String) }
fun interface I10 { fun run() }
interface I11 { var v: Int }
interface I12 { fun toString2(): String; override fun toString(): String; override fun equals(other: Any?): Boolean }

abstract class S1 : I1 { fun x() {} }
abstract class S2 : I2 { fun x() {} }
abstract class S3 : I3 { override fun a() {}; fun x() {} }
abstract class S4 : I3 { override fun a() {}; override fun b() {}; fun x() {} }
abstract class S5 : I4 { fun x() {} }
abstract class S6 : I4 { override val p = 1; fun x() {} }
abstract class S7(override val p: Int) : I4 { fun x() {} }
abstract class S8(override val p: Int) : I4
abstract class S9 : I5 { fun x() {} }
abstract class S10 : I6 { fun x() {} }
abstract class S11 : I7 { fun x() {} }
abstract class S12 : I7 { override fun <T> g(x: T) {}; fun x() {} }
abstract class S13 : I7 { override fun <U> g(x: U) {}; fun x() {} }
abstract class S14 : I8<String> { override fun f(x: String) {}; fun x() {} }
abstract class S15 : I8<String> { override fun f(x: String) {}; override fun h(x: List<String>) {}; fun x() {} }
abstract class S16 : I8<String> { override fun f(x: Int) {}; override fun h(x: List<String>) {}; fun x() {} }
abstract class S17<T> : I8<T> { override fun f(x: T) {}; override fun h(x: List<T>) {}; fun x() {} }
abstract class S18 : I9 { override fun o(x: Int) {}; fun x() {} }
abstract class S19 : I9 { override fun o(x: Int) {}; override fun o(x: String) {}; fun x() {} }
abstract class S20 : I10 { fun x() {} }
abstract class S21 : I10 { override fun run() {}; fun x() {} }
abstract class S22 : I11 { override var v = 1; fun x() {} }
abstract class S23 : I11 { override val v = 1; fun x() {} }
abstract class S24 : I12 { fun x() {} }
abstract class S25 : I12 { override fun toString2() = ""; fun x() {} }
abstract class S26 : I1, I3 { override fun a() {}; fun x() {} }
abstract class S27 : I1, I3 { override fun a() {}; override fun b() {}; fun x() {} }
abstract class S28 : I1, Runnable { override fun a() {}; fun x() {} }
abstract class S29 : I1, Runnable { override fun a() {}; override fun run() {}; fun x() {} }
abstract class S30 : I1 by Impl1() { fun x() {} }
class Impl1 : I1 { override fun a() {} }

// --- own class chains ------------------------------------------------------------------
abstract class B1 { abstract fun f(); abstract val v: Int; fun c() {} }
abstract class B2 : B1() { override fun f() {}; override val v = 1; fun x() {} }
abstract class B3 : B1() { override fun f() {}; fun x() {} }
abstract class B4 : B2() { fun y() {} }
abstract class B5 : B3() { fun y() {} }
abstract class B6 : B3() { override val v = 2; fun y() {} }
open class B7 : B6() { fun z() {} }
abstract class B8 : B1() {  }
abstract class B9 : B1()
abstract class B10 : B2()
abstract class B11(val q: Int) : B1()
abstract class B12(q: Int) : B1()
abstract class B13 : B1() { constructor(x: Int) : super() }
abstract class B14 : B1 { constructor() : super() }
abstract class B15 { protected abstract fun p() }
abstract class B16 : B15() { override fun p() {}; fun x() {} }
abstract class B17 : B15() { fun x() {} }
abstract class B18 { open fun o() {}; fun c() {} }
abstract class B19 : B18() { fun x() {} }
abstract class B20 : B18() { abstract override fun o() }
abstract class B21 : B20() { override fun o() {}; fun x() {} }
abstract class B22 : B20() { fun x() {} }

// --- own members -----------------------------------------------------------------------
abstract class M1 { abstract val v: Int }
abstract class M2 { abstract var v: Int; fun x() {} }
abstract class M3 { val v: Int get() = 1 }
abstract class M4 { constructor(x: Int) }
abstract class M5 { constructor(x: Int) { }; abstract fun f() }
abstract class M6 { init { } }
abstract class M7 { companion object { fun x() {} } }
abstract class M8 { class Nested; fun x() {} }
abstract class M9 { class Nested }
abstract class M10(val a: Int, val b: String)
abstract class M11(a: Int, val b: String) { abstract fun f() }
abstract class M12(a: Int, b: String)
abstract class M13() {}
abstract class M14 { val a by lazy { 1 } }
abstract class M15 { lateinit var s: String }
abstract class M17 { fun <T> g(x: T) {} }
abstract class M18 { private fun p() {} }
abstract class M19 { abstract inner class Inner { fun i() {} } }
abstract class M20 { enum class E { A } ; fun x() {} }
abstract class M21 { abstract fun f(); abstract fun g() }
abstract class M22 { internal fun f() {} }
abstract class M23 { open fun f() {} }

// --- kinds -----------------------------------------------------------------------------
sealed class K1 { fun x() {} }
open class K2 { fun x() {} }
interface K3 { fun x() {} }
enum class K4 { A; fun x() {} }
object K5 { fun x() {} }
annotation class K6
data class K7(val a: Int)
fun interface K8 { fun f() }
abstract class `K9 q` { fun x() {} }
abstract class K10 { fun x() {} }

class Outer {
    abstract class Nested { fun x() {} }
    inner abstract class Inner { fun x() {} }
    abstract class N2 : Runnable { fun x() {} }
    abstract class N3 : I1 { override fun a() {}; fun x() {} }
    companion object {
        abstract class InCompanion { fun x() {} }
    }
}

fun local() {
    abstract class Local1 { fun x() {} }
    abstract class Local2 : Runnable { override fun run() {}; fun x() {} }
    val o = object : Runnable { override fun run() {} }
}

@Suppress("AbstractClassCanBeConcreteClass")
abstract class Sup1 { fun x() {} }

class SupOuter {
    @Suppress("AbstractClassCanBeConcreteClass")
    abstract class Sup2 { fun x() {} }
    abstract class Sup3 { fun x() {} }
}

// --- unknown supertypes ----------------------------------------------------------------
abstract class U1 : Unknown() { fun x() {} }
abstract class U2 : Unknown { fun x() {} }
abstract class U3 : com.example.Missing<Int> { fun x() {} }
abstract class U4(val a: Int) : Unknown()
abstract class U5 : I1, Unknown { override fun a() {}; fun x() {} }
