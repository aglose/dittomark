package adv

class U1 {
    override fun toString(): String = throw Exception()
    override fun hashCode(): Int = if (true) throw Exception() else 1
    override fun equals(other: Any?): Boolean { run { throw Exception() } }
    protected fun finalize() { fun g() { throw Exception() } }
    fun `toString`(x: Int): String { throw Exception() }
    companion object {
        override fun toString(): String = throw Exception()
    }
    inner class I { override fun toString(): String = throw Exception() }
    val o = object { override fun toString(): String = throw Exception() }
    init {
        val o2 = object { override fun toString(): String = throw Exception() }
    }
    val p get() = object { override fun toString(): String = throw Exception() }
    fun q(x: Any = object { override fun toString(): String = throw Exception() }) {}
}
fun toString(): String = throw Exception()
fun hashCode() { val l = { fun toString(): String = throw Exception() } }
val anon = fun() { fun toString(): String = throw Exception() }
val lam = { fun toString(): String = throw Exception() }
val lam2 = run { class L { override fun toString(): String = throw Exception() } }
enum class U2 {
    A { override fun toString(): String = throw Exception() };
    override fun toString(): String = "x"
}
interface U3 { fun toString(): String; fun hashCode(): Int = throw Exception() }
abstract class U4 { abstract override fun toString(): String }
fun equals() = 1
fun finalize() {
    try {} finally {}
}
fun toString(x: Int) { "${throw Exception()}" }
