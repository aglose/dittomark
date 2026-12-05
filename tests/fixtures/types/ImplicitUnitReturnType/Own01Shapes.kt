package own01

fun nullableLet(x: String?) = x?.let { println(it) }
fun ifNoElse(b: Boolean) = if (b) println() else Unit
fun qualifiedUnit() = kotlin.Unit
fun runUnit() = run { println() }
fun throwing() = TODO()
fun `backticked name`() = println()
fun <T> generic(t: T) = println(t)
fun listAdd(xs: MutableList<Int>) = xs.add(1)
fun listClear(xs: MutableList<Int>) = xs.clear()

internal fun internalFun() = println()
private fun privateFun() = println()

private class Hidden {
    fun inHidden() = println()
}

internal class Internal {
    fun inInternal() = println()
}

open class Open {
    protected fun prot() = println()
    open fun openFun() = println()
    internal open fun internalOpen() = println()

    class Nested {
        fun inNested() = println()
    }

    companion object {
        fun inCompanion() = println()
    }

    private object Inner {
        fun inPrivateObject() = println()
    }
}

class Sub : Open() {
    override fun openFun() = println()
    override fun internalOpen() = println()
}

interface I {
    fun inInterface() = println()
}

enum class E {
    A {
        override fun f() = println()
    };

    open fun f() = println()
}

val anon = object {
    fun inAnon() = println()
}

fun outer() {
    fun local() = println()
    class Local {
        fun inLocal() = println()
    }
}

@PublishedApi
internal fun published() = println()

fun javaVoid(sb: Thread) = sb.start()
fun javaNonVoid(sb: StringBuilder) = sb.append("a")
fun assignment(xs: IntArray) = xs.set(0, 1)
