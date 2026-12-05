package p.args

class Outer<T> {
    inner class Inner<U>
    class Nested
    fun f(a: Inner<Void>) {}
}
val a: Outer<Void>.Inner<String>? = null
val b: Outer<String>.Inner<Void>? = null
val c: Outer<String>.Nested? = null
val d: Outer.Nested? = null
class Num<N : Number>
val e: Num<Void>? = null
val f: Map.Entry<Void, Void>? = null
val g: kotlin.collections.List<Void>? = null
val h: Array<out Void>? = null
val i: Array<in Void>? = null
val j: List<*>? = null
val k: (Void, Void) -> Void = null!!
val l: ((Void) -> Void)? = null
val m: List<(Void) -> Unit>? = null
val n: suspend Void.(Void) -> Void = null!!
fun o(vararg v: Void) {}
fun <T> p(x: T) where T : Comparable<Void> {}
val q: Comparable<Void?> = null!!
val r: Class<Void> = null!!
val s: Class<Void>? = Void::class.java
val t = emptyList<Void?>()
val u = arrayOf<Void>()
fun v() {
    val x = Any() as List<Void>
    val y = Any() is List<*>
    val z = null as Void?
}
class W<T : Void>
typealias Fun1 = (Void) -> Void
typealias Gen<T> = Map<T, Void>
val x: Gen<String>? = null
val y: Gen<Void>? = null
typealias Chain = Alias2
typealias Alias2 = java.lang.Void
val z: Chain? = null
typealias Nul = Void?
val aa: Nul = null
val bb: Nul? = null
typealias Swallow<T> = String
val cc: Swallow<Void>? = null
