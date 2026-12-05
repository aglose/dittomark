package own03

fun a(list: List<String>, map: Map<String, String>, arr: Array<String>, ms: MutableMap<String, String>, e: Exception) {
    throw IllegalStateException(list[0])
    throw IllegalStateException(map["k"])
    throw IllegalStateException(arr[0])
    throw IllegalStateException(ms["k"])
    throw IllegalStateException(list.get(0))
    throw IllegalStateException(list.first())
    throw IllegalStateException(list[0].trim())
    throw IllegalStateException(map.getValue("k"))
    throw IllegalStateException(arr.joinToString())
}

fun b() {
    throw IllegalStateException().also { println(); throw IllegalStateException("x") }
}

fun c(x: Any, e: Exception) {
    throw IllegalStateException(x as? String)
    throw IllegalStateException(x.toString())
    throw IllegalStateException("${x}")
    throw IllegalStateException(StringBuilder().append("x").toString())
    throw IllegalStateException(x.hashCode().toString())
    throw IllegalStateException(java.lang.String("x"))
    throw IllegalStateException(System.getProperty("x"))
    throw IllegalStateException(System.getenv("x"))
    throw IllegalStateException(x.javaClass.name)
    throw IllegalStateException(x.javaClass.simpleName)
    throw IllegalStateException(Thread.currentThread().name)
    throw IllegalStateException(e.localizedMessage)
    throw IllegalStateException(e.stackTraceToString())
    throw IllegalStateException(x::class.simpleName)
    throw IllegalStateException(x::class.qualifiedName)
}

fun e(rest: Array<out String>, ml: MutableList<out String>, l: List<out String>, vararg more: String, star: List<*>, inv: MutableList<String>) {
    throw IllegalStateException(rest[0])
    throw IllegalStateException(ml[0])
    throw IllegalStateException(ml.first())
    throw IllegalStateException(l[0])
    throw IllegalStateException(l.first())
    throw IllegalStateException(more[0])
    throw IllegalStateException(more.first())
    throw IllegalStateException(star[0])
    throw IllegalStateException(inv[0])
    throw IllegalStateException(rest.first())
    throw IllegalStateException(rest.joinToString())
}

fun smart(x: Any, y: Any?, z: String?) {
    if (x is String) throw IllegalStateException(x)
    if (y is String) throw IllegalStateException(y)
    if (z != null) throw IllegalStateException(z)
}

fun smart2(z: String?, w: Any) {
    if (z == null) return
    if (w !is String) return
    throw IllegalStateException(z)
}

fun smart3(w: Any) {
    if (w !is String) return
    throw IllegalStateException(w)
}

fun d(s: String, t: T<String>) {
    throw IllegalStateException(t.value)
    throw IllegalStateException(t.get())
    throw IllegalStateException(t.alias)
    throw IllegalStateException(Companion.NAME)
    throw IllegalStateException(NAME)
    throw IllegalStateException(s.let { it })
    throw IllegalStateException(s.let { it.length })
    throw IllegalStateException(run { s })
    throw IllegalStateException(with(s) { this })
    throw IllegalStateException(buildString { append("x") })
    throw IllegalStateException(lazyValue)
    throw IllegalStateException(delegated)
}

const val NAME = "n"
val lazyValue: String by lazy { "a" }
val delegated by lazy { "b" }
typealias Str = String
class T<V>(val value: String) {
    fun get(): V? = null
    val alias: Str = ""
    companion object {
        const val NAME = "x"
    }
}
