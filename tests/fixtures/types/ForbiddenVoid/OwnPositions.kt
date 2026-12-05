package p.pos

annotation class Ann<T>
interface A<T>
open class B<T>
class Box<T> {
    val size: Int = 0
}
fun <T> generic(): T? = null
fun plain(): Int = 0

val prop: Void? = null
fun ret(): Void? = null
fun Void.receiver() {}
fun Void?.nullableReceiver() {}
val Void.extProp: Int get() = 1
val typeArg: List<Void> = emptyList()
val nested: List<Map<String, Void?>>? = null
val fnParam: ((Void) -> Unit)? = null
val fnNamedParam: (x: Void) -> Unit = {}
val fnRet: () -> Void = { null!! }
val fnRecv: Void.() -> Unit = {}
val suspendFn: suspend (Int) -> Void = { null!! }
val anyIs = Any() is Void
val anyNotIs = Any() !is Void
val anyAs = Any() as Void
val anyAsQ = Any() as? Void
fun w(x: Any) = when (x) {
    is Void -> 1
    !is Void -> 2
    else -> 3
}
fun catches() {
    try {
    } catch (e: Void) {
    }
}
fun <T : Void> bound() {}
fun <T> where1() where T : Void {}
class D : A<Void>
class E : B<Void>()
class F(val x: Void?, y: Void?) : A<Void> by object : A<Void> {}
class G {
    constructor(a: Void)
}
@Ann<Void>
class H
fun calls() {
    generic<Void>()
    unknownCall<Void>()
    plain<Void>()
    listOf<Void>()
    mutableMapOf<Int, Void>()
    val k = Array<Void>::class
    val r = Box<Void>::size
    val l = { a: Void -> }
    val m = fun(a: Void): Void { return a }
    val (c: Void, d) = Pair(null!!, 1)
    for (i: Void in listOf<Nothing>()) {}
    val n: Void? = null
}
typealias Alias = Void
typealias AliasList = List<Void>
val viaAlias: Alias? = null
val viaAliasList: AliasList? = null
fun <T> dnn(t: T & Any, u: List<T & Any>) {}
var setter: Int = 0
    set(value: Int) { val q: Void? = null }
val getter: Any?
    get(): Void? = null
val obj = object : A<Void> {}
val paren: (Void)? = null
val annotated: @Ann<Int> Void? = null
val lit = Void::class
val litQ = java.lang.Void::class
val ref = Void::toString
val refQ = Void?::toString
val qualified: java.lang.Void? = null
val contextual = Void.TYPE
