package pm

class C1 protected constructor(protected val p: Int) {
    protected val a = 1
    /** doc */
    protected fun f() {}
    // plain
    protected var v = 2
    protected class N
    protected object O
    protected interface I
    protected typealias T = Int
    protected constructor(x: String) : this(1)
    protected init {}
    protected val (d1, d2) = 1 to 2
    protected enum class En { A }
    protected companion object {
        protected val inCompanion = 1
    }
    protected fun finalize() {}
    protected fun finalize(x: Int) {}
    protected override fun toString() = ""
    override protected fun hashCode() = 1
    protected abstract fun abs()
    @Suppress("ProtectedMemberInFinalClass") protected fun supp() {}
    protected
    fun split() {}
    protected fun `finalize`() {}
    fun body() {
        class Local {
            protected fun lf() {}
        }
        val o = object {
            protected fun ol() {}
        }
    }
    inner class Inner {
        protected fun inf() {}
    }
    protected val x: Int
        protected get() = 1
}

class C2 @Inject protected constructor()
class C3 private constructor()
data class D(val x: Int) {
    protected fun f() {}
}
abstract class Ab { protected fun f() {} }
open class Op { protected fun f() {} }
sealed class Se { protected fun f() {} }
enum class En(protected val v: Int) {
    A(1) {
        protected fun inA() {}
        protected val pa = 1
    },
    B(2);
    protected fun f() {}
}
interface If { protected fun f() {} }
annotation class An protected constructor()
value class V protected constructor(val x: Int) { protected fun f() {} }
expect class Ex { protected fun f() }
object Obj { protected fun f() {} }
fun interface FI { fun f() }
inline class IC(val x: Int) { protected fun f() {} }
class Empty protected constructor()
private class Pv { protected fun f() {} }
open class O2 {
    class NestedFinal { protected fun f() {} }
    protected companion object
}
class WithNamedCompanion {
    protected companion object Named
    companion object Other
}
class Generic<T> { protected fun <U> g() {} }
class Ext { protected fun String.ext() {} protected val String.e: Int get() = 1 }
