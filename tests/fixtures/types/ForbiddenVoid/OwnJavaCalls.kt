package p.j

import java.util.*
import java.util.concurrent.*
import java.util.concurrent.atomic.AtomicReference
import java.util.concurrent.atomic.AtomicReference as Ref
import java.util.function.Consumer

class KBox<T> { fun <R> m(): R? = null }
class MyRef : AtomicReference<String>()
class Sup1 : AtomicReference<Void>()
val o = object : AtomicReference<Void>() {}
typealias R<T> = AtomicReference<T>

fun statics() {
    Collections.emptyList<Void>()
    java.util.Collections.emptyList<Void>()
    CompletableFuture.completedFuture<Void>(null)
    CompletableFuture.supplyAsync<Void> { null }
    Arrays.asList<Void>()
    Objects.requireNonNull<Void>(null)
    Optional.empty<Void>()
    List.of<Void>()
}
fun members(l: java.util.ArrayList<String>, f: CompletableFuture<String>, k: KBox<Int>, m: MyRef) {
    f.thenApply<Void> { null }
    l.toArray<Void>(arrayOfNulls<Void>(0))
    k.m<Void>()
    CompletableFuture<String>().thenApply<Void> { null }
}
fun ctors() {
    AtomicReference<Void>(null)
    Ref<Void>()
    R<Void>()
    CompletableFuture<Void>()
    FutureTask<Void> { null }
    LinkedBlockingQueue<Void>(1)
    TreeMap<String, Void>()
    WeakHashMap<Void, Void>()
    ConcurrentHashMap<List<Void>, (Void) -> Void>()
    AtomicReference<Void>().set(null)
    val a = AtomicReference<Void>()
    val b: AtomicReference<Void> = AtomicReference<Void>()
    AbstractMap.SimpleEntry<Void, Void>(null, null)
}
fun quals() {
    AtomicReference<Void>::get
    AtomicReference<Void>::class
    Consumer<Void>::accept
    AtomicReference<Void>.foo()
    AtomicReference<Void>.bar
}
fun nested() {
    AtomicReference<List<Void>>()
    listOf<AtomicReference<Void>>()
    AtomicReference<Void>(listOf<Void>().firstOrNull())
    Consumer<Void> { listOf<Void>(); val x: Void? = null }
}
