package fixtures.nullable

val a: String ? = null
val b: String? = null
val c: List<String ?>? = null
val d: List<String> ? = null
val e: (() -> Unit) ? = null
val f: String  ? = null
val g: String /* comment */? = null
val h: String
    ? = null

fun foo(x: Int ?, y: Map<String?, Int ?>): Any ? {
    val z = x as? Int
    val w = y?.size ?: 0
    return x
}

class Box<T : Any ?>(val t: T?)

typealias Maybe = String ?

fun bar() {
    val l: ((Int) -> Unit) ? = null
    val m = null as String ?
    val n: Array<out Any ?> = emptyArray()
}
