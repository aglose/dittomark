package adv2

annotation class Ann

fun comments(
    a: Int, // trailing
    /** doc */ // plain after doc
    Bad1: Int,
    // plain
    /** doc2 */
    Bad2: Int,
    /** doc3 */

    // plain after a blank line
    Bad3: Int,
    /* block */ /** doc4 */ Bad4: Int,
    /** doc5 */ @Ann vararg Bad5: Int,
) {}
fun f2(a: Int /** dangling */, Bad6: Int) {}
fun f3(a: Int, /** before the line break */
    Bad7: Int) {}
fun f4(@param:Ann Bad8: Int) {}
inline fun f5(crossinline Bad9: () -> Unit) {}
fun f6(/** doc */
       /* c */ noinline Bad10: () -> Unit) {}
fun <T> T.f7(Bad11: T) {}
fun f8(Bad12: Int = 1, ok: Int = Bad12) {}
fun f9(Bad13: (Int) -> Unit = { Inner -> }) {}
fun f10(`Bad 14`: Int, `good`: Int, `Bad15`: Int) {}
fun f11(`_`: Int) {}
fun f13(x: Int, Bad16: Int,) {}
class K {
    fun String.f14(Bad17: Int) {}
    fun interface S { fun run(Bad18: Int) }
    constructor(/** doc */ Ctor1: Int, // trailing
        /* c */ Ctor2: Int)
}
val v = listOf(1).map(fun(Bad19: Int) = Bad19)
fun f15() = fun(Bad20: Int) {}
fun outer() { fun local(Bad21: Int) {}; val l = fun(Bad22: Int) {} }
operator fun Int.invoke(Bad23: Int) = 1
suspend fun f16(Bad24: Int) {}
@Suppress("FunctionParameterNaming") fun f17(Bad25: Int) {}
fun f18(@Suppress("FunctionParameterNaming") Bad26: Int, Bad27: Int) {}
context(Ctx: String) fun f19(Bad28: Int) {}
fun f20(vararg `Bad29`: Int) {}
class Prim(
    // plain
    val Prim1: Int,
    /** doc */ private val Prim2: Int,
    /** doc */
    @Ann override val Prim3: Int,
    protected var Prim4: Int, Prim5: Int,
) : Base(Prim5) {
    constructor(Sec1: String) : this(1, 2, 3, 4, 5)
}
open class Base(Base1: Int)
data class D @Ann constructor(@Ann val D1: Int)
class Gen<T>(val G1: T)
enum class En(val E1: Int) { A(1) { fun inEntry(EntryP: Int) {} } }
object Obj { class InObj(val O1: Int) { fun g(OP: Int) {} } }
val lit = object { inner class InLit(val L1: Int) { fun g(LP: Int) {} } }
fun withLocal() { class Loc(val Loc1: Int); class Loc2 { constructor(Loc2P: Int) } }
annotation class AnnWith(val A1: Int)
@JvmInline value class Val(val V1: Int)
expect class Exp(E2: Int)
class InDefault(val x: Any = object { inner class Z(val Hidden: Int) { fun h(HiddenP: Int) {} } })
fun inDefault(x: Any = object { inner class Z(val Hidden2: Int) { fun h(HiddenP2: Int) {} } }) {}
val lam = { p: Int -> class InLam(val InLam1: Int) { fun q(InLamP: Int) {} } }
