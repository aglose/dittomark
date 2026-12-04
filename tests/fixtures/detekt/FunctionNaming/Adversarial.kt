package adversarial

annotation class Ann
class Foo { class Inner }
class Foo2; class Foo3<T>; class Foo4; class Foo5; class Foo6; class Foo7; class Foo8; class Foo10; class Foo11
class Foo12; class Foo13; class Foo14; class Foo15; class Foo17; class Foo19; class Foo20; class Foo21; class Foo22

// Names as written.
fun `backtick name`() {}
fun `ok`() {}
fun Bad() {}
fun _private() {}
fun a_b() {}
fun É() {}
fun é() {}
fun aé() {}
fun a() {}
fun a1() {}
fun A() {}
fun test1Test() {}
fun
    OnNextLine() {}
fun /* c */ AfterComment() {}
fun <T> Generic() {}
fun <T> T.GenericExt() {}
fun String.Ext() {}
fun String?.NullableExt() {}
fun (String).ParenExt() {}
fun (() -> Unit).FunTypeExt() {}
fun Foo.Inner.NestedExt() {}
fun @Ann String.AnnotatedExt() {}
fun List<Int>.GenericReceiverExt() {}
fun Map<String, List<Int>>.DeepReceiverExt() {}
suspend fun Suspend() {}
inline fun <reified T> Reified() {}
infix fun Int.Infix(o: Int) = 1
operator fun Foo.Plus(o: Foo) = this
operator fun Foo.plus(o: Foo) = this
tailrec fun Tailrec() {}
external fun External()
private fun Private() {}
internal fun Internal() {}
@Ann fun Annotated() {}
@Suppress("FunctionNaming") fun Suppressed() {}
@Suppress("FunctionName") fun SuppressedAlias() {}
expect fun Expect()
actual fun Actual() {}
override fun TopOverride() {}

// The factory exception.
fun Foo(): Foo = Foo()
fun Foo2(): adversarial.Foo2 = Foo2()
fun Foo3(): Foo3<Int> = Foo3()
fun Foo4(): Foo4? = null
fun Foo5(): (Foo5) = Foo5()
fun Foo6(): @Ann Foo6 = Foo6()
fun `Foo7`(): Foo7 = Foo7()
fun Foo8(): `Foo8` = Foo8()
fun Foo9(): Foo.Inner = Foo.Inner()
fun Inner(): Foo.Inner = Foo.Inner()
fun Foo10(): suspend () -> Foo10 = { Foo10() }
fun Foo11(): () -> Foo11 = { Foo11() }
fun <T> T.Foo12(): Foo12 = Foo12()
fun Foo13(): (((Foo13))) = Foo13()
fun Foo14(): (Foo14)? = null
fun Foo15(): (@Ann Foo15) = Foo15()
fun Foo16(): dynamic = 1
fun <Foo17> Foo17(): Foo17 where Foo17 : Any = TODO()
fun Foo18() = Foo()
fun Foo19(): /* c */ Foo19 = Foo19()
fun Foo20()
    : Foo20 = Foo20()
fun Foo21(): Foo21 { return Foo21() }
suspend fun Foo22(): Foo22 = Foo22()
fun <T : Any> Definitely(): T & Any = TODO()
fun String.String(): String = this
fun Foo.Foo(): Foo = this
fun Unit(): Unit {}
fun Int(): kotlin.Int = 1
fun kotlin(): kotlin.Int = 1
fun Nothing(): Nothing = TODO()
fun Array(): Array<Array<Int>> = TODO()
fun List(): List<*> = TODO()
fun Pair(): Pair<Int, Int> = TODO()
fun `Pair2`(): `Pair2` = TODO()
fun Function(): Function<Int> = TODO()
fun Star(): (Star) -> Unit = TODO()
fun Recv(): Recv.() -> Unit = TODO()

// Everywhere: the visitor calls super, so nested functions are all checked.
class Members {
    fun MemberBad() {}
    override fun OverrideBad() {}
    override fun toString() = ""
    fun Members(): Members = this
    companion object {
        fun CompanionBad() {}
        fun Members(): Members = Members()
    }
    object Nested { fun NestedBad() {} }
    init { fun InInit() {} }
    val p: Int get() { fun InGetter() {}; return 1 }
    val l = { fun InLambda() {} }
    constructor() { fun InConstructor() {} }
}
interface Iface { fun IfaceBad(); fun DefaultBad() {} }
enum class E { A { fun EntryBad() {}; override fun OverEntry() {} }; open fun OverEntry() {} }
val obj = object : Iface { override fun IfaceBad() {}; fun LiteralBad() {} }
val anon = fun() { fun InAnon() {} }
val anonNamedLike = fun Foo.() {}
fun outer(p: () -> Unit = { fun InDefault() {} }) {
    fun LocalBad() {}
    fun localGood() {}
    fun Foo(): Foo = Foo()
    val l = { fun InLocalLambda() {} }
    class Local { fun LocalMemberBad() {} }
    object : Any() { fun InStatementLiteral() {} }
    if (true) { fun InIf() {} }
    val s = "${run { fun InTemplate() {}; 1 }}"
}
fun interface Sam { fun Run() }
@Suppress("FunctionNaming") class SuppressedClass { fun SuppressedMember() {} }
class Ctx { fun String.MemberExt() {} }
