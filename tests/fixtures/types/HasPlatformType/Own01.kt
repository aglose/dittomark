package own01

import java.util.ArrayList

fun topLevel() = System.getProperty("a")
val topLevelProp = System.getProperty("a")
internal val internalProp = System.getProperty("a")
private fun privateTop() = System.getProperty("a")

fun notNullJava() = System.lineSeparator()
fun javaList() = java.util.Collections.emptyList<String>()
val elvis = System.getProperty("a") ?: "b"
fun branches(b: Boolean) = if (b) System.getProperty("a") else System.getProperty("b")
fun mixed(b: Boolean) = if (b) System.getProperty("a") else "b"
val lambda = { System.getProperty("a") }
val withGetter get() = System.getProperty("a")
val delegated by lazy { System.getProperty("a") }
fun String.ext() = System.getProperty(this)
val notNull = System.getProperty("a")!!
fun safe() = System.getProperty("a")?.trim()
fun javaCtor() = ArrayList<String>()
fun javaToString() = StringBuilder().toString()

private class PrivateHolder {
    val inPrivateClass = System.getProperty("a")
    fun inPrivateClassFun() = System.getProperty("a")
}

open class Base {
    protected open fun prot(): String? = null
    open fun pub(): String? = null
}

class Derived : Base() {
    override fun prot() = System.getProperty("a")
    override fun pub() = System.getProperty("a")
    public override fun toString() = System.getProperty("a")
    protected val protectedProp = System.getProperty("a")

    class Nested {
        val nested = System.getProperty("a")
    }

    inner class Inner {
        fun inner() = System.getProperty("a")
    }

    companion object {
        val inCompanion = System.getProperty("a")
        const val CONST = "x"
    }
}

object Singleton {
    fun inObject() = System.getProperty("a")
}

enum class E {
    A {
        override fun f() = System.getProperty("a")
    };

    abstract fun f(): String?
}

interface I {
    val inInterface get() = System.getProperty("a")
    fun inInterfaceFun() = System.getProperty("a")
}

fun locals() {
    val local = System.getProperty("a")
    fun localFun() = System.getProperty("a")
    class Local {
        val inLocalClass = System.getProperty("a")
    }
    val o = object {
        val inObjectExpression = System.getProperty("a")
    }
    println(local + localFun() + Local().inLocalClass + o.inObjectExpression)
}
