package p.more

import java.util.function.Consumer

class Holder {
    class Void
    object Obj
}
fun Holder.ext() {
    val x: Void? = null
}
fun withReceiver(h: Holder) {
    with(h) { val x: Void? = null }
    h.apply { val y: Void? = null }
}
fun calls() {
    listOf<Void, Void>()
    val v: () -> Unit = {}
    v<Void>()
    Void<Void>()
    "".length<Void>
    unknownCall { val x: Void? = null }
    unknown.deeper { it.more { val y: Void? = null; listOf<Void>() } }
    val z = unknown<Void> { a: Void -> }
}
val delegated: Int by lazy<Void> { 1 }
val bad: List<Void> by unknownDelegate<Void>()
annotation class A(val x: Int)
@A(listOf<Void>().size)
fun annotated() {}
fun defaults(x: Any = emptyList<Void>()) {}
object O : Consumer<Void> {
    override fun accept(t: Void?) {}
}
val c = object : Consumer<Void> {
    override fun accept(t: Void) {}
}
val l = Consumer<Void> { it: Void -> }
class G<T : Comparable<Void>>(val t: T) : Consumer<List<Void>> by TODO()
fun <T> T.gen(): Void where T : Comparable<T>, T : List<Void> = TODO()
fun unreachable() {
    return
    val x: Void? = null
}
val whenSubject = when (val s: Void? = null) { else -> s }
val elvis = (null as Void?) ?: error("")
val tryExpr = try { null as Void? } catch (e: Exception) { null }
