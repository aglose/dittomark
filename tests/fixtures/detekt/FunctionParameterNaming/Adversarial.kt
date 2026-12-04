package adversarial

annotation class Ann(val f: () -> Unit = {})
class Foo
open class Base { open fun over(BAD: Int) {} }

fun f1(BAD: Int) {}
fun String.f2(BAD: Int, vararg ALSO: Int) {}
fun f3(noinline BAD: () -> Unit, crossinline `B`: () -> Unit) {}
val anon = fun(BAD: Int) {}
val anonExt = fun Foo.(BAD: Int) {}
val lam = { BAD: Int -> }
val lamDestructured = { (A, B): Pair<Int, Int> -> }
fun f4(cb: (BAD: Int) -> Unit, cb2: (Foo.(BAD: Int) -> Unit)?) {}
fun f5(x: Int = run { fun inner(BAD: Int) {}; 1 }, BAD2: Int = 2) {}
fun f6(_unused: Int, `_`: Int, __: Int, a_b: Int, A: Int, aB9: Int, é: Int, aé: Int, `a b`: Int, `ok`: Int) {}
override fun f7(BAD: Int) {}
fun <T> f8(BAD: T, ALSO: List<T> = emptyList()) {}
fun f9(@Ann BAD: Int, /** doc */ BAD2: Int, /* c */ BAD3: Int, // trailing
       BAD4: Int,
       /** doc */ @Ann vararg BAD5: Int,
       /***/ BAD6: Int,
       /**/ BAD7: Int,
       @Ann({ fun inAnnotation(NESTED: Int) {} }) ok: Int,
) {}
fun f10(
    BAD
    : Int,
    vararg
    BAD2: Int,
) {}
fun f11(BAD: Int,) {}
fun f12(BAD: (NESTED: Int) -> Unit = { NESTED_LAMBDA: Int -> }) {}
fun f13(data: Int, value: Int, Open: Int, field: Int, Get: Int, `in`: Int, `In`: Int) {}
fun f14(@Suppress("FunctionParameterNaming") BAD: Int, BAD2: Int) {}
@Suppress("FunctionParameterNaming") fun f15(BAD: Int) {}
fun f16(ok: Int) { @Suppress("FunctionParameterNaming") fun local(BAD: Int) {}; fun local2(BAD: Int) {} }
external fun f17(BAD: Int)
expect fun f18(BAD: Int)
operator fun Foo.plus(BAD: Foo) = this
infix fun Foo.with(BAD: Foo) = this
suspend fun f19(BAD: Int) {}
inline fun <reified T> f20(BAD: T) {}
fun f21(BAD: Int) = BAD
fun f22(BAD: suspend (NESTED: Int) -> Unit) {}
fun f23(BAD: Foo.() -> Unit, ALSO: @Ann Foo) {}
tailrec fun f24(BAD: Int) {}
fun f25(ok: Int = listOf(1).map(fun(BAD_IN_DEFAULT: Int): Int { return 1 }).size) {}

class Members(val CTOR: Int, x: () -> Unit = { fun inCtorDefault(BAD: Int) {} }) : Base() {
    override fun over(BAD: Int) {}
    fun member(BAD: Int) {}
    operator fun plus(BAD: Members) = this
    constructor(SECONDARY: String) : this(1)
    abstract fun abs(BAD: Int)
    companion object { fun inCompanion(BAD: Int) {} }
    object Nested { fun inNested(BAD: Int) {} }
    init { fun inInit(BAD: Int) {} }
    var p: Int
        get() { fun inGetter(BAD: Int) {}; return 1 }
        set(VALUE) { fun inSetter(BAD: Int) {} }
    val l = { fun inLambda(BAD: Int) {} }
    val o = object : Base() { override fun over(BAD: Int) {}; fun inLiteral(BAD: Int) {} }
    inner class Inner { fun inInner(BAD: Int) {} }
}
interface Iface { fun a(BAD: Int); fun b(BAD: Int) {} }
enum class E { A { override fun v(BAD: Int) {}; fun own(BAD: Int) {} }; open fun v(BAD: Int) {} }
fun interface Sam { fun run(BAD: Int) }
fun local() {
    fun inner(BAD: Int) {}
    listOf(1).map(fun(BAD: Int): Int { return BAD })
    val x = fun Int.(BAD: Int) {}
    try { } catch (BAD: Exception) { fun inCatch(BAD: Int) {} }
    for (BAD in 1..2) { fun inFor(BAD: Int) {} }
    for ((A, B) in listOf(1 to 2)) { }
    val l = { P: Int -> fun inLambdaWithParam(BAD: Int) {} }
    val m = { P: Int -> val n = fun(BAD: Int) {} }
    class Local { fun localMember(BAD: Int) {}; override fun over(BAD: Int) {} }
    val s = "${fun(BAD: Int) {}}"
}
typealias Fn = (BAD: Int) -> Unit
val fnType: (BAD: Int) -> Unit = {}
val prop: Int by lazy { fun inDelegate(BAD: Int) {}; 1 }
