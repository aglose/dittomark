@file:JvmName("Facade")
package p

class Foo {
    fun Foo() {}
    fun foo() {}
    constructor()
    /** Doc. */
    @Deprecated("x")
    private fun Foo(x: Int): Int = x
    fun String.Foo() = 1
    val Foo: Int get() = 1
    companion object {
        fun Foo(s: String) {}
        @JvmStatic fun Foo(d: Double) {}
    }
    class Inner {
        // comment
        fun Inner() {}
    }
    inner class In2 { suspend fun In2() {} }
}

object Obj { fun Obj() {} }

interface Bar { fun Bar() }

abstract class Abs { abstract fun Abs() }

class `Back tick` { fun `Back tick`() {} }

class Ärger { fun Ärger() {} }

class É { fun É() {} }

class ǅ { fun ǅ() {} }

class `foo` { fun `foo`() {} }

class _X { fun _X() {} }

enum class E { A { fun A() {} }; fun E() {} }

fun Facade() {}
fun CasesKt() {}

fun local() {
    class Local { fun Local() {} }
    val o = object : Runnable { override fun run() {} fun Runnable() {} }
}

object Outer { class C { fun C() {} } }
data class D(val x: Int) { fun D() {} }

class G {
    /* first block */
    fun G() {}
    fun x() {} // trailing
    fun G(a: Short) {}
    /** KDoc. */
    // plain
    fun G(a: Long) {}
    // plain
    /** KDoc. */
    fun G(a: Int) {}
    /** KDoc. */

    fun G(a: Byte) {}
    /* block */ fun G(a: Char) {}
    @Suppress("x") /** inner doc */ fun G(a: Float) {}
}
class H { /* same line */ fun H() {} }
