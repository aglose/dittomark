fun interface FunI {
    fun f()
}

interface Ext {
    fun String.f()
    fun String?.f()
    fun List</* c */ Int>.f()
    fun List<Int>.f()
    fun @Suppress("x") String.g()
    fun `String.f`()
    fun f(x: Int)
    fun f()
    fun <T> T.f()
    fun <T> T.f(x: Int)
}

interface WithCompanion {
    fun a()
    private fun b() {}
    val c: Int
    private val d: Int get() = 1
    companion object {
        fun e() {}
        private fun f() {}
        val g = 1
        const val h = 1
        private val i = 1
        class Nested
        object O
    }
}

interface TwoCompanions {
    fun a()
    companion object A { fun x() {} }
    companion object B { fun y() {} }
}

interface Nested {
    interface Inner {
        fun a()
        fun b()
    }
    class C { fun c() {} fun d() {} }
    fun e()
}

interface `Back Ticked` {
    fun a()
    fun `a`()
}

interface Annotated {
    @Deprecated("x") fun a()
    /** doc */
    fun b()
    // comment
    fun c()
}

interface PrivateModifierInAnnotation {
    @get:JvmName("x") val a: Int
    public fun b()
    protected fun c()
    internal fun d()
}

fun local() {
    interface LocalI { fun a(); fun b() }
}

class NotInterface { fun a() {} fun b() {} }
object Obj { fun a() {} }
