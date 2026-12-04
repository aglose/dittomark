package adversarial

annotation class Ann(val f: () -> Unit = {})
interface Base { val BAD: Int }

class A1(BAD: Int)
class A2(val BAD: Int, var ALSO: Int)
class A3(private val BAD_P: Int, private BAD_Q: Int)
class A4(override val BAD: Int) : Base
class A5(vararg val BAD: Int)
class A6(@Ann val BAD: Int, @param:Ann BAD2: Int, @field:[Ann] val BAD3: Int)
class A7(
    /** doc */
    val BAD: Int,
    /** doc */ @Ann private val BAD2: Int,
    // line
    val BAD3: Int, // trailing
    /* block */ /** doc */ /* block2 */ val BAD4: Int,
    /** doc1 */ /** doc2 */ val BAD5: Int,
    /***/ val BAD6: Int,
    /**/ val BAD7: Int,
    /** doc */

    // line after doc
    val BAD8: Int,
    val a: Int, /** after comma */ val BAD9: Int,
    val b: Int /** before comma */, val BAD10: Int,
    /* /** nested */ */ val BAD11: Int,
    /** multi
     * line
     */
    private
    val BAD12: Int,
)
class A8 private constructor(val BAD: Int)
class A9 @Ann constructor(val BAD: Int)
class A10 /** doc */ (val BAD: Int)
class A11(/** doc */ val BAD: Int)
class A12 {
    constructor(BAD: Int)
    constructor(private BAD: Int, x: Int)
    constructor(/** doc */ BAD: Int, x: String) : this(1)
    private constructor(vararg BAD: String)
}
enum class En(val BAD: Int) {
    A(1) { }, B(2);
    constructor(BAD2: String) : this(1)
}
annotation class Ann2(val BAD: Int)
data class Dc(val `BAD`: Int, val `good`: Int, val `is bad`: Int, val `a`: Int)
class K1(val a: Int = run { class Inner(val NESTED: Int); 1 }, val BAD: Int = 2)
class K2(val f: (BAD: Int) -> Unit)
class K3(val x: Int) {
    inner class N(val BAD: Int)
    fun f() { class Local(val BAD: Int) }
    companion object { class InCompanion(private val BAD: Int) }
    val p = object { inner class InLiteral(val BAD: Int) }
    init { class InInit(val BAD: Int) }
}
val o = object { inner class P(val BAD: Int) }
fun f(x: Any = object { inner class InDefault(val BAD: Int) }) {
    class Local(val BAD: Int)
    val l = { class InLambda(private val BAD: Int) }
    val m = { p: Int -> class InLambdaWithParam(val BAD: Int) }
    for (i in 1..2) { class InFor(val BAD: Int) }
    try { } catch (e: Exception) { class InCatch(val BAD: Int) }
    val an = fun(p: Int) { class InAnon(val BAD: Int) }
}
var prop: Int
    get() = 1
    set(v) { class InSetter(val BAD: Int) }
class Q1(_bad: Int, val `_`: Int, val __: Int, val a_b: Int, val A: Int, val aB9: Int, val é: Int, val aé: Int)
class Q2(private vararg val BAD: Int, private   override val BAD2: Int)
class Q3(internal val BAD: Int, protected val BAD2: Int, public val BAD3: Int)
class Q4(noinline BAD: () -> Unit, crossinline BAD2: () -> Unit)
class Q5<T>(val BAD: T, val ALSO: List<T> = emptyList())
class Q6(val BAD: Int,)
class Q7(
    val
    BAD: Int,
    @Ann
    val BAD2: Int,
    @Ann({ class InAnnotation(val NESTED: Int) }) val ok: Int,
)
expect class Q8(BAD: Int)
interface I1(val BAD: Int)
class Q9(val BAD: Int = 1) { constructor(BAD: String, x: Int = run { class InSecondaryDefault(val NESTED: Int); 1 }) : this() }
class Q10(@Suppress("ConstructorParameterNaming") val BAD: Int, val BAD2: Int)
class Q11 @Suppress("ConstructorParameterNaming") constructor(val BAD: Int)
@Suppress("ConstructorParameterNaming") class Q12(val BAD: Int) { constructor(BAD: String) : this(1) }
class Q13 { @Suppress("ConstructorParameterNaming") constructor(BAD: Int); constructor(BAD: String) }
class Q14(val x: Int) : Base by object : Base { override val BAD = 1 }
class Q15(private val private: Int, val `private`: Int, private val Private: Int)
class Q16(val value: Int, val data: Int, val Open: Int, val field: Int, val Get: Int)
