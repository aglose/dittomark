package oak

abstract interface I1 {
    abstract val a: Int
    abstract var b: Int
    abstract fun f()
    @Suppress("x") abstract fun g()
    /** doc */ abstract fun h()
    abstract class Nested {
        abstract fun n()
    }
    abstract interface NestedI {
        abstract fun n()
    }
    companion object {
        abstract val c: Int
    }
    fun withBody() {
        abstract class Local { abstract fun l() }
    }
    abstract override fun toString(): String
    public abstract fun pub()
    abstract
    fun nl()
    val x: Int abstract get
    abstract val y: Int get() = 1
    abstract fun <T> gen(): T
    abstract suspend fun s()
    abstract fun String.ext()
    abstract val String.extv: Int
    abstract fun abstract()
    @Ann abstract fun ann()
    abstract @Ann fun ann2()
    abstract abstract fun twice()
    abstract typealias T = Int
    abstract object O
    abstract inner class Inn
}

abstract fun interface F1 {
    abstract fun f()
}

sealed interface S1 {
    abstract fun f()
}

abstract class C1 {
    abstract fun f()
    interface Inner {
        abstract fun f()
    }
}

fun top() {
    abstract interface LocalI {
        abstract fun l()
    }
    val o = object : I1 {
        override fun f() {}
    }
}

enum class E {
    A;
    interface InEnum { abstract fun f() }
}

expect interface Ex {
    abstract fun f()
}

@Suppress("OptionalAbstractKeyword")
interface Supp {
    abstract fun f()
}

interface Supp2 {
    @Suppress("OptionalAbstractKeyword")
    abstract fun f()
}

interface Empty
abstract interface EmptyAbs
annotation class Ann
