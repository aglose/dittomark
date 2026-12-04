package cases

data internal class Test1(val test: String)
actual private class Test2(val test: String)
annotation expect class Test3
internal data class Ok1(val test: String)
private actual class Ok2(val test: String)
expect annotation class Ok3
private /* comment */ data class Ok4(val test: String)
data /* comment */ private class Bad4(val test: String)
lateinit internal var test5: String
internal lateinit var ok5: String
class Foo(vararg private val strings: String) {}
class Foo2(private vararg val strings: String) {}

/** A doc comment, which is not part of the modifier list. */
@Deprecated("x") inline private fun <reified T> annotated(noinline crossinline a: () -> T, vararg noinline b: () -> Unit) {}

@Suppress("ModifierOrder")
data internal class Suppressed(val test: String)

class Outer<in T, out R> {
    inner private class Inner
    companion private object {
        const private val A = 1
        @JvmStatic
        external
        private fun ext()
    }
    override public final operator fun equals(other: Any?): Boolean = false
    infix operator fun plus(o: Outer<T, R>) = this
    operator infix fun minus(o: Outer<T, R>) = this
    suspend inline fun a() {}
    inline suspend fun b() {}
    tailrec private suspend fun c() {}
    open protected abstract val p: Int
    sealed private interface S
    value private class V(val v: Int)
    enum private class E { A }
    private fun interface G { fun f() }
    final override fun toString() = ""
    override final fun hashCode() = 0
    var x: Int = 0
        inline private set
    fun types(a: suspend () -> Unit, b: List<out T>, c: Comparable<in R>) {}
    fun <reified out X> weird() {}
    fun params(noinline vararg a: Int, crossinline vararg b: Int) {}
    expect actual fun both()
    public private fun twoVisibilities() {}
    private private fun same() {}
    private public private fun three() {}
}
