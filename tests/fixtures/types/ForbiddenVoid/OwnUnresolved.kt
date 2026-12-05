package p.unres

val a: Unknown<Void>? = null
val b: Map<Unknown, Void>? = null
val c: (Void) -> Unknown = { null!! }
val d: Unknown.(Void) -> Unit = {}
val e: List<Void, Void>? = null
val f: Void<Int>? = null
val g: String<Void>? = null
val h: java.util.Unknown<Void>? = null
val i: List<Unknown<Void>>? = null
@Unknown<Void>
class J
fun k() {
    Unknown<Void>()
    something.else1<Void>()
    val x = "".nothing<Void>()
}
class L : Unknown<Void>()
class M<T> {
    val m: T<Void>? = null
}
val n: Pair<Void>? = null
