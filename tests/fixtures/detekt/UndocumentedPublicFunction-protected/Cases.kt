package cases

fun noComment1() {}

object Test {
    fun noComment1() {}
}

class Test1 {
    object Test2 {
        fun noComment1() {}
    }
}

class Test3 {
    companion object {
        fun noComment1() {}
        public fun noComment2() {}
    }
}

interface Test4 {
    fun noComment1()
}

/**
 * Comment
 */
fun commented1() {}

class Test5 {
    /**
     *
     */
    fun commented() {}
}

class Test6 {
    internal fun no1(){}
    private fun no2(){}
}

/**
 * Comment
 */
fun commented() {
    fun iDontNeedDoc() {}
}

internal class NoComments {
    fun nope1() {}
    public fun nope2() {}
}

private class NoComments2 {
    fun nope1() {}
    public fun nope2() {}
}

private object Test7 {
    fun noComment1() {}
}

open class Test8 {
    protected fun noComment1() {}
    protected open fun noComment2() {}
    override fun toString() = ""
    protected override fun finalize() {}
}

internal interface Foo {
    interface Bar {
        fun f() {
        }
    }
}

class Foo2 {
    private class Bar {
        class Baz {
            fun f() {
            }
        }
    }
}

private object Foo3 {
    class Bar {
        fun f() {
        }
    }
}

// --- beyond the Spec -------------------------------------------------------------------------

open class Protected {
    protected class InProtected {
        fun inProtectedClass() {}
        protected fun protectedInProtectedClass() {}
    }

    protected object ProtectedObject {
        fun inProtectedObject() {}
    }

    protected companion object {
        fun inProtectedCompanion() {}
    }
}

// a plain comment is not documentation
fun plainComment() {}

/* neither is a block comment */
fun blockComment() {}

@Deprecated("x")
/** The doc comment after the annotation documents the function. */
fun docAfterAnnotation() {}

@Deprecated("x") /** Between annotation and modifier. */ public fun docInsideModifiers() {}

fun /** A doc comment anywhere among the function's parts counts. */ docAfterKeyword() {}

fun docBeforeBody() /** Before the body. */ {}

fun docBeforeExpression() = /** Before the expression body. */ 1

fun docInsideBody() {
    /** Inside the body: not the function's. */
}

fun docOnParameter(/** The parameter's doc is not the function's. */ a: Int) {}

/** First. */
/** Second. */
fun twoDocs() {}

/** Doc separated by a blank line still binds. */

fun docThenBlankLine() {}

/** Doc with a comment in between. */
// comment
fun docThenComment() {}

fun <T> generic(t: T): T = t

fun String.extension() {}

suspend fun suspending() {}

inline fun <reified T> inlined() {}

operator fun Test1.plus(other: Test1) = this

infix fun Test1.with(other: Test1) = this

tailrec fun recursive() {}

external fun native()

expect fun expected()

actual fun actualFun() {}

public fun explicitPublic() {}

fun `backticked name`() {}

val property = object {
    fun inObjectLiteral() {}
}

val lambda = {
    fun inLambda() {}
}

val anonymous = fun() {}

val anonymousWithReceiver = fun String.() {}

fun outer() {
    fun local() {}
    class Local {
        fun inLocalClass() {}
    }
    val o = object {
        fun inLocalObject() {}
    }
}

class Members(val x: Any = object { fun inDefault() {} }) : Any() {
    init {
        fun inInit() {}
    }

    constructor(a: Int) : this(object { fun inDelegation() {} })

    val p: Int
        get() {
            fun inGetter() {}
            return 1
        }

    val q = run {
        fun inInitializer() {}
        1
    }

    fun member() {}

    inner class Inner {
        fun inInner() {}
    }

    enum class E {
        A {
            fun inEntry() {}
            override fun overridden() {}
        },
        B;

        open fun overridden() {}
        abstract class Nested {
            abstract fun abstractFun()
        }
    }

    annotation class Ann

    interface I {
        fun inInterface()
        fun withBody() {}
        private fun privateInInterface() {}
    }

    fun interface FunI {
        fun single()
    }
}

class DelegateArgs : Base(object { fun inSuperCall() {} }.toString())

open class Base(s: String)

enum class Args(val v: Any) {
    A(object {
        fun inEnumEntryArgument() {}
    }),
}
