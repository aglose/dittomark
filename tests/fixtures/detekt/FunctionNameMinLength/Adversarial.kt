package adversarial

annotation class Ann(val f: () -> Unit = {})
class Foo

fun a() {}
fun ab() {}
fun abc() {}
fun `a`() {}
fun `ab`() {}
fun `a b`() {}
fun `😀`() {}
fun `😀a`() {}
fun `é`() {}
fun `éé`() {}
fun `ééé`() {}
fun é() {}
fun 字() {}
fun 字字字() {}
fun _() {}
fun __() {}
fun
    x() {}
fun /* c */ y() {}
fun <T> g() {}
fun <T> T.h() {}
fun String.e() {}
fun (() -> Unit).r() {}
fun Foo.Companion.c() {}
fun @Ann String.s() {}
infix fun Int.to(o: Int) = 1
operator fun Foo.get(i: Int) = 1
operator fun Foo.xy(i: Int) = 1
override fun ov() {}
private operator fun Foo.op() = 1
suspend fun su() {}
external fun ex()
expect fun xp()
@Ann fun an() {}
@Suppress("FunctionNameMinLength") fun s1() {}
@Suppress("FunctionMinNameLength") fun s2() {}
@Suppress("FunctionMinLength") fun s3() {}
@Suppress("naming") fun s4() {}
val anon = fun() { fun ia() {} }
val lambda = { fun il() {} }
val getter: Int get() { fun ig() {}; return 1 }
var setter: Int
    get() = 1
    set(v) { fun st() {} }
val byLazy by lazy { fun bl() {}; 1 }
val literal = object { fun lf() {}; val x = { fun ll() {} } }
@Ann({ fun pa() {} }) val annotatedProp = 1
@Ann({ fun fa() {} }) fun annotatedFun() {}
@Ann({ fun ca() {} }) class AnnotatedClass
fun outer(p: () -> Unit = { fun dp() {} }) {
    fun lo() {}
    val l = { fun lx() {} }
    class Local { fun lm() {} }
    object : Any() { fun sl() {} }
    val o = object { fun ol() {} }
}
fun exprBody() = object { fun eb() {} }
class Members(val p: () -> Unit = { fun cd() {} }) {
    fun m() {}
    override fun o() {}
    operator fun i() {}
    fun mm() { fun nested() {}; fun n() {} }
    companion object { fun c() {} }
    object Nested { fun n() {} }
    init { fun ii() {} }
    val q: Int get() { fun gg() {}; return 1 }
    val l = { fun la() {} }
    constructor() : this({}) { fun cc() {} }
    inner class Inner { fun im() {} }
}
interface Iface { fun f(); fun d() {} }
enum class E { A { fun e() {}; override fun v() {} }; open fun v() {} }
fun interface Sam { fun r() }
typealias Fn = (a: Int) -> Unit
