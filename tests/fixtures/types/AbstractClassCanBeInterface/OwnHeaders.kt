package own2

interface Iface
interface Iface2 : Iface
open class OpenClass
abstract class AbstractClass
typealias ClassAlias = OpenClass
typealias IfaceAlias = Iface
annotation class Ann
enum class En { A }
object Obj
fun interface Fun {
    fun f()
}

abstract class B1 : Iface
abstract class B2 : Iface2
abstract class B3 : OpenClass()
abstract class B4 : AbstractClass()
abstract class B5 : ClassAlias()
abstract class B6 : IfaceAlias
abstract class B7 : Fun
abstract class B8 : Unresolved
abstract class B9 : Unresolved()
abstract class B10 : Iface, Unresolved
abstract class B11 : Comparable<B11>
abstract class B12 : Any()
abstract class B13 : Exception()
abstract class B14 : java.io.Serializable
abstract class B15 : java.lang.Object()
abstract class B16 : Runnable, Iface
abstract class B17<T> : Comparable<T>
abstract class B18 : kotlin.collections.AbstractList<Int>()
abstract class B19 : Iface by object : Iface {}
abstract class B20 : Iface by Impl20()
class Impl20 : Iface

sealed class S1
sealed class S2 : Iface
sealed class S3 : OpenClass()
sealed class S4 {
    abstract val x: Int
}
sealed class S5(val x: Int)
sealed class S6 {
    data object A : S6()
    class B : S6()
}
sealed class S7 {
    private constructor()
}
sealed class S8 private constructor()
sealed class S9 {
    protected constructor()
}
sealed interface SI

abstract class C1 {
    abstract fun f()
    class Nested {
        fun g() {}
    }
}

abstract class C2 {
    abstract fun f()
    inner class Inner
}

abstract class C3 {
    abstract fun f()
    enum class E { X }
}

abstract class C4 {
    abstract fun f()
    internal interface I
}

abstract class C5 {
    abstract fun f()
    internal enum class E { X }
}

abstract class C6 {
    abstract fun f()
    internal annotation class An
}

abstract class C7 {
    abstract fun f()
    internal data class D(val x: Int)
}

abstract class C8 {
    abstract fun f()
    internal typealias T = Int
}

abstract class C9 {
    abstract fun f()
    internal companion object
}

abstract class C10 {
    abstract fun f()
    internal fun g() {}
}

abstract class C11 {
    internal abstract fun f()
    abstract fun g()
}

abstract class C12 {
    abstract fun f()
    protected abstract fun g()
}

abstract class C13 {
    public abstract fun f()
    abstract val x: Int
    abstract var y: Int
}

abstract class C14 {
    abstract fun f()
    open fun g() {}
    open val x: Int get() = 1
    open var y: Int = 2
}

abstract class C15 {
    abstract fun f()
    open fun g() {}
    final fun h() {}
}

abstract class C16 {
    abstract fun f()
    open fun g() {}
    private fun h() {}
}

abstract class C17 {
    open class Nested
    abstract fun f()
}

abstract class C18 {
    abstract fun f()
    fun interface Inner {
        fun g()
    }
}

abstract class C19(val a: Int, val b: Int) {
    abstract fun f()
}

abstract class C20(open val a: Int) {
    abstract fun f()
}

abstract class C21 {
    abstract fun f()
    constructor(a: Int) : this()
    constructor()
}

abstract class C22 {
    open val a: Int = 1
    open val b: Int = 2
}

abstract class C23 {
    open val a: Int = 1
    val b: Int = 2
}

abstract class C24 {
    abstract val a: Int
    val b: Int by lazy { 1 }
}

abstract class C25 {
    abstract fun f()
    var b: Int = 0
        private set
}

abstract class C26 {
    abstract fun f() {}
}

abstract class C27 {
    open val a: Int
        get() = 1
    open fun g(): Int = 1
}

abstract class C28 {
    abstract fun f()
    @Deprecated("x") fun g() {}
}

abstract class C29 {
    abstract fun f()
    companion object {
        fun g() {}
    }
}

abstract class C30 {
    abstract fun f()
    object Obj2 {
        fun g() {}
    }
}

abstract class C31 {
    abstract fun f()
    init { }
    constructor()
}

abstract class C32 {
    abstract fun f()
    val inInit: Int
    init { inInit = 1 }
}

abstract class C33 {
    abstract fun f()
    constructor() : this(1)
    private constructor(a: Int)
}

abstract class C34 {
    abstract fun f()
    private constructor(a: Int)
    constructor() : this(1) {
        val x = 1
    }
}

abstract class C35 {
    abstract fun f()
    constructor() : this(1) {
    }
    constructor(a: Int)
}

abstract class C36 {
    abstract fun f()
    constructor() : super()
}

class Wrapper {
    abstract class W1 {
        abstract fun f()
    }
    inner abstract class W2 {
        abstract fun f()
    }
}

fun local() {
    abstract class L1 {
        abstract fun f()
    }
    val o = object {
        abstract class L2 {
            abstract fun f()
        }
    }
}

val prop = object {
    abstract class L3 {
        abstract fun f()
    }
}

class WithInit {
    init {
        abstract class L4 {
            abstract fun f()
        }
    }
    val x = run {
        abstract class L5 {
            abstract fun f()
        }
    }
}

@Suppress("AbstractClassCanBeInterface")
abstract class Suppressed1 {
    abstract fun f()
}

@Suppress("unused", "AbstractClassCanBeInterface")
abstract class Suppressed2

expect abstract class E1 {
    abstract fun f()
}

expect abstract class E2 {
    fun f()
}

abstract class WithKdoc {
    /** doc */
    abstract fun f()
}

abstract class `Backticked class` {
    abstract fun f()
}
