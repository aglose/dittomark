package cases2

fun interface FunInterface {
    fun f()
    fun g() {}
}

interface I {
    fun a() {}
    val p: Int get() = 1
    fun b() = run { fun inner() {} }
    companion object {
        fun c() {}
    }
    object O { fun d() {} }
    class C { fun e() {} }
    enum class E { X { override fun toString() = "" }, Y; fun f() {} }
}

abstract class A2 {
    open fun o() {}
    abstract fun ab()
    override fun toString(): String { return "" }
    override fun hashCode() = 0
    override fun equals(other: Any?): Boolean {
    }
    protected open override fun finalize() {}
}

class C3 : A2() {
    override fun ab() {}
    override fun ab2() { /* c */ }
    override fun ab3() {
        // c
    }
}

fun top() {}
fun String.ext() {}
fun <T> gen() {}
fun anon() {
    val f = fun() {}
    val g = fun Int.() {}
    listOf(1).forEach(fun(x) {})
    fun local() {}
    fun localComment() { /** kdoc */ }
}
val prop = fun() {}
val prop2: () -> Unit get() = fun() {}
class Defaults(val f: () -> Unit = fun() {})
fun withDefault(f: () -> Unit = fun() {}) {}
@Suppress("EmptyFunctionBlock") fun suppressed() {}
fun semi() { ; }
fun semi2() { ;; }
fun twoSemi() { ; ; }
inline fun inl() {}
suspend fun s() {}
operator fun Int.invoke() {}
infix fun Int.x(y: Int) {}
tailrec fun t() {}
external fun ext2()
expect fun exp()
fun withLabel() = l@{ }
