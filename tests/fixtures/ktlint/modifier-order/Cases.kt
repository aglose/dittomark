package cases

abstract class A {
    abstract protected fun a()

    protected abstract fun b()

    open override fun toString(): String = ""

    abstract internal val c: Int

    @Deprecated("x") lateinit public var d: String

    public @Deprecated("x") open fun e() {}

    override @Volatile @Deprecated("y") public var f: Int = 0

    final override fun hashCode(): Int = 0

    inline infix operator fun plus(other: A): A = this

    suspend public fun g() {}

    @[Deprecated("z") Volatile] private var h = 1

    private @[Deprecated("z")] var i = 2

    companion object
}

data internal class B(val x: Int)

internal data class C(val x: Int)

enum private class D { X }

sealed public class E

inline public fun <reified T> f(vararg noinline x: () -> T) {}

fun g(noinline vararg x: () -> Unit) {}

expect internal fun h()

value @JvmInline class V(val x: Int)

annotation public class Ann

infix inline fun Int.k(o: Int) = this + o

operator suspend fun Int.invoke() {}

tailrec private fun t(n: Int): Int = if (n == 0) 0 else t(n - 1)

const private val K = 1

external private fun ext()

class F {
    inner private class G

    open protected fun o() {}

    override public fun toString(): String = super.toString()

    final public val p = 1
}

private
    @Deprecated("x")
    fun multi() {}

private /* c */ public fun comment() {}
