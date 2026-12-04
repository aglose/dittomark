package cases

class A {
    protected fun stuff() {}
}

open class OpenA {
    open fun stuff() {}
    protected open fun more() {}
    open internal fun evenMore() { }
}

interface I {
    fun stuff() {}
    fun declared()
    private fun privateDefault() {}

    companion object {
        fun inCompanion() {}
    }

    object Nested {
        fun inObject() {}
    }

    class NestedClass {
        fun inNestedClass() {}
    }

    enum class NestedEnum {
        X {
            fun inEntry() {}
            override fun over() {}
        };

        open fun over() {}
        fun plain() {}
    }

    fun withLocal() {
        fun local() {}
        val o = object : Runnable {
            override fun run() {}
        }
        val l = fun() {}
    }
}

fun interface FI {
    fun run()
    fun def() {}
}

fun a() {
    fun b() {}
}

fun empty() {}

open class Base {
    open fun stuff() {}
}

class B1 : Base() {
    override fun stuff() {}
}

class B2 : Base() {
    override fun stuff() {
        TODO("Implement this")
    }
}

class B3 : Base() {
    override fun stuff() {
        // this is necessary...
    }
}

private interface Listener {
    fun listenThis()

    fun listenThat()
}

private class AnimationEndListener : Listener {
    override fun listenThis() {
        // no-op
    }

    override fun listenThat() {

    }
}

val anon = fun() {}
val anonWithParameter = fun(x: Int) { }
val anonCommented = fun() { /* nothing */ }

fun expressionLambda() = {}
fun expressionUnit() = Unit
fun semicolon() { ; }
fun lineComment() { // c
}
fun blockComment() { /* c */ }
fun kdocComment() { /** c */ }
fun commentAfter() {} // c
fun commentBefore() /* c */ {}

abstract class Abs {
    abstract fun x()
    fun y() {}
    final override fun z() {}
    internal open fun w() {}
}

object Obj {
    fun f() {}
    override fun toString() {}
}

enum class En {
    A {
        override fun f() {}
    },
    B {
        override fun f() {
        }

        fun own() {}
    };

    open fun f() {}
    fun g() {}
}

fun String.ext() {}
fun <T> generic() where T : Any {}
suspend fun susp() {}
inline fun inl(block: () -> Unit) {}
operator fun Int.plus(other: String) {}
external fun ext2()
fun typed(): Unit {}
fun typedCommented(): Unit {
    // nothing
}

class WithConstructor {
    constructor() {}

    init {}
}

val getter: Int get() {}
var setter: Int = 0
    set(value) {}

fun outer() {
    run { fun inner() {} }
    listOf(1).forEach(fun(x) {})
}

fun multiline()
{
}

@Suppress("EmptyFunctionBlock")
fun suppressed() {}

class Annotated {
    @JvmStatic fun annotated() {}
    @Deprecated("x") override fun over() {}
}

class Local {
    fun f() {
        class InFunction {
            fun g() {}
        }
    }
}
