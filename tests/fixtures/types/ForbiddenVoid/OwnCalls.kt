package p.calls

import java.util.function.Consumer
import java.util.function.Function
import java.util.concurrent.Callable
import java.util.concurrent.atomic.AtomicReference

fun interface Fi<T> { fun run(t: T?) }
interface Plain<T>
class Box<T>(val t: T? = null) {
    class Nested<U>
    inner class Inner<U>
    companion object {
        fun <R> make(): R? = null
        val x = 1
    }
}
class Inv { companion object { operator fun <T> invoke(): T? = null } }
object Obj { operator fun <T> invoke(): T? = null }
typealias C<T> = Consumer<T>
typealias BoxV<T> = Box<T>
class Holder { val make: () -> Unit = {} }

fun sam() {
    Consumer<Void> { }
    Consumer<Void>({ })
    Consumer<Void>(::println)
    Fi<Void> { }
    Fi<Void>({ })
    C<Void> { }
    java.util.function.Consumer<Void> { }
    Function<Void, Void> { it }
    Callable<Void> { null }
    Comparator<Void> { a, b -> 0 }
    Consumer<List<Void>> { }
    val a = Consumer<Void> { }
    val b: Any = Fi<Void> { }
    take(Consumer<Void> { })
    Consumer<Void> { }.accept(null)
    Comparable<Void> { 0 }
    Plain<Void> { }
    Consumer<Void>()
    Consumer<Void, Void> { }
}
fun take(x: Any) {}
fun ctors() {
    ArrayList<Void>()
    HashMap<String, Void>()
    LinkedHashSet<Void>()
    java.util.ArrayList<Void>()
    kotlin.collections.ArrayList<Void>()
    Pair<Int, Void?>(1, null)
    Box<Void>()
    BoxV<Void>()
    p.calls.Box<Void>()
    Box.Nested<Void>()
    Box<Void>().Inner<Void>()
    AtomicReference<Void>()
    Array<Void?>(1) { null }
    kotlin.collections.listOf<Void>()
    Box.make<Void>()
    Box.Companion.make<Void>()
    Inv<Void>()
    Obj<Void>()
    Holder().make<Void>()
    sequence<Void> { }
    buildList<Void> { }
    emptyList<Void>().map<Void, Void> { it }
    Result.success<Void?>(null)
    Missing<Void> { }
    Missing<Void>()
}
fun quals() {
    Box<Void>.make<String>()
    Box<Void>.x
    Box<Void>.Companion.x
    Box<Void>.Nested<String>()
    val k = Box<Void>.Nested::class
}
val top = Consumer<Void> { }
val top2 by lazy { Consumer<Void> { } }
class Del : Consumer<String> by Consumer<String>({ val x: Void? = null })
fun lam() = Runnable { val x: Void? = null; listOf<Void>() }
