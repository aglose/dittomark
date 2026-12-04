package cases

class Final protected constructor(protected val notVisited: Int) {
    /** Doc: the finding starts here. */
    protected var i = 0
    // A comment directly above.
    protected fun f() {}
    protected class Nested { protected val alsoFinal = 1 }
    protected object Obj { protected val notLookedAt = 1 }
    protected companion object { protected val notLookedAtEither = 1 }
    protected constructor() : this(1)
    protected typealias T = Int
    protected override fun toString() = ""
    protected fun finalize() {}
    protected fun finalize(x: Int) {}
    private protected fun finalize() {}
    protected override fun finalize() {}
    protected val finalize = 1
    protected lateinit var l: String
    protected abstract fun abs()
    protected init { }
    protected val (a, b) = 1 to 2
    @Suppress("ProtectedMemberInFinalClass")
    protected val suppressed = 1
    internal protected val both = 1
    fun local() {
        class Local { protected val x = 1 }
        val o = object { protected val notAClass = 1 }
    }
}

open class Open { protected val x = 1; class InnerFinal { protected val y = 1 } }
abstract class Abstract { protected val x = 1 }
sealed class Sealed { protected val x = 1 }
enum class Enum { A { protected val inEntry = 1 }, B; protected val x = 1 }
interface Interface { protected fun f() }
object Object { protected val x = 1 }
data class Data(protected val x: Int) { protected val y = 1 }
annotation class Ann(protected val x: Int)
class Two {
    protected companion object A
    protected companion object B { }
}
class NoBody protected constructor()
class NoBody2 @Deprecated("x") protected constructor(x: Int)
final class ExplicitFinal { protected val x = 1 }
value class V(val v: Int) { protected fun f() {} }
@Suppress("ProtectedMemberInFinalClass")
class Suppressed { protected val x = 1 }
