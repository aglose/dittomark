package cases

interface A0 {}
abstract interface A1 { abstract var x: Int }
abstract interface A2 { abstract fun x() }
abstract class A3 { abstract fun x() }

public abstract interface B {
    /** Doc. */
    @Deprecated("x") public abstract fun annotated()
    abstract val v: Int
    private abstract inner class NotReported
    abstract class Nested { abstract fun inNested() }
    abstract interface NestedI { abstract fun inNestedInterface() }
    companion object { abstract class C }
    abstract abstract fun twice()
    fun local() {
        abstract class Local { abstract fun f() }
        abstract interface LocalI { abstract fun f() }
    }
}

abstract fun interface Fi { abstract fun f() }

@Suppress("OptionalAbstractKeyword")
abstract interface Suppressed { abstract fun f() }

interface PartlySuppressed {
    @Suppress("OptionalAbstractKeyword")
    abstract fun f()
    abstract fun g()
}

enum class E { A { abstract fun f() } }
object O { abstract fun f() }
abstract
interface Split { fun f() }
