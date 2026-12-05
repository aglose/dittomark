package own1

interface Empty
interface WithFun {
    fun f()
}
interface WithDefault {
    fun d() {}
}
interface WithVal {
    val v: Int
}
open class Concrete
abstract class AbstractBase {
    abstract fun a()
}
abstract class AbstractBase2 {
    abstract fun a()
    fun b() {}
}

abstract class A1 : Runnable {
    abstract val x: Int
}

abstract class A2 : Empty {
    abstract fun g()
}

abstract class A3 : WithFun {
    abstract fun g()
}

abstract class A4 : WithFun {
    override fun f() {}
    abstract fun g()
}

abstract class A5 : WithFun {
}

abstract class A6 : WithDefault {
}

abstract class A7 : WithDefault {
    abstract fun g()
}

abstract class A8 : WithFun {
    override fun f() {}
}

abstract class A9 : WithVal {
    abstract fun g()
    abstract val w: Int
}

abstract class A10 : Empty, WithFun {
    abstract fun g()
}

abstract class A11 : Comparable<A11> {
    abstract val x: Int
}

abstract class A12 : WithFun by Impl() {
    abstract fun g()
}

class Impl : WithFun {
    override fun f() {}
}

abstract class A13 : WithFun by Impl() {
}

abstract class A14 : Runnable, Empty

abstract class A15 : Empty {
    open val o: Int = 1
}

abstract class A16 : Empty {
    open fun o() {}
}

abstract class A17 : Empty {
    open fun o() {}
    abstract fun g()
}

abstract class A18 {
    open fun o() {}
}

abstract class A19 {
    open fun o() {}
    abstract fun g()
}

abstract class A20 {
    open var o: Int = 1
}

abstract class A21 {
    open val o: String = "s"
}

abstract class A22 {
    open val o: Int = -1
}

abstract class A23 {
    open val o: Boolean = true
}

abstract class A24 {
    open val o: Char = 'c'
}

abstract class A25 {
    open val o: Int? = null
}

abstract class A26 {
    open val o: Double = 1.5
}

abstract class A27 {
    open val o: Long = 1L
}

abstract class A28 {
    open val o: Int = (1)
}

abstract class A29 {
    open val o: Int = 1 + 2
}

const val CONST_A = 1
val NON_CONST = 1

abstract class A30 {
    open val o: Int = CONST_A
}

abstract class A31 {
    open val o: Int = NON_CONST
}

abstract class A32 {
    open val o: Int = Int.MAX_VALUE
}

abstract class A33 {
    companion object {
        const val K = 1
    }
    open val o: Int = K
}

abstract class A34 {
    open val o: Int = Companion.K
    companion object {
        const val K = 1
    }
}

abstract class A35 {
    open val o: Int = UNRESOLVED
}

abstract class A36(open val p: Int)
abstract class A37(open val p: Int = 1) {
    abstract fun g()
}
abstract class A38(val p: Int) {
    abstract fun g()
}
abstract class A39(p: Int) {
    abstract fun g()
}
abstract class A40 {
    abstract fun g()
    constructor(p: Int)
}
abstract class A41 {
    abstract fun g()
    constructor() {
        println()
    }
}
abstract class A42 {
    abstract fun g()
    constructor() {
    }
}
abstract class A43 {
    abstract fun g()
    internal class I
}
abstract class A44 {
    abstract fun g()
    private class I
}
abstract class A45 {
    abstract fun g()
    class I
}
abstract class A46 {
    abstract fun g()
    interface I
}
abstract class A47 {
    abstract fun g()
    companion object
}
abstract class A48 {
    abstract fun g()
    internal object O
}
abstract class A49 {
    abstract fun g()
    init {
        println()
    }
}
abstract class A50 {
    abstract fun g()
    val prop: Int get() = 1
}
abstract class A51 {
    abstract fun g()
    lateinit var prop: String
}
abstract class A52 {
    abstract fun g()
    val prop by lazy { 1 }
}
abstract class A53 {
    abstract fun g()
    private fun p() {}
}
abstract class A54 {
    abstract fun g()
    private val p = 1
}
abstract class A55 {
    abstract fun g()
    protected open val p: Int = 1
}
abstract class A56 {
    abstract fun g()
    final override fun toString() = ""
}
abstract class A57 {
    abstract fun g()
    override fun toString() = ""
}
abstract class A58 {
    abstract fun g()
    suspend fun s() {}
}
abstract class A59 {
    abstract fun g()
    inline fun i() {}
}
abstract class A60 {
    abstract fun g()
    fun String.ext() {}
}
abstract class A61 {
    abstract fun g()
    @Suppress("x") fun s() {}
}
abstract class A62 {
    @Suppress("AbstractClassCanBeInterface")
    abstract fun g()
}
@Suppress("AbstractClassCanBeInterface")
abstract class A63 {
    abstract fun g()
}
abstract class A64 {
    abstract fun <T> g(t: T): T
}
abstract class A65<T> {
    abstract fun g(t: T): T
}
abstract class A66 {
    abstract fun g()
    var v: Int = 0
        abstract set
}
abstract class A67 private constructor() {
    abstract fun g()
}
abstract class A68 protected constructor() {
    abstract fun g()
}
abstract class A69 internal constructor() {
    abstract fun g()
}
abstract class A70 constructor() {
    abstract fun g()
}
abstract class A71() {
    abstract fun g()
}
abstract class A72 {
    private constructor(a: Int)
    abstract fun g()
}
abstract class A73 {
    private constructor()
    constructor(a: Int)
    abstract fun g()
}
