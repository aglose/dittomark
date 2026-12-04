// Adversarial cases: names, nesting, odd class shapes.
package adversarial

data class Names(val x: Int) {
    fun `to back ticked`() {}
    fun `back ticked`() {}
    fun String.ext() {}
    fun String.toExt() {}
    fun <T> generic(t: T) = t
    /** doc */ fun withDoc() {}
    // plain
    fun withComment() {}
    @Suppress("DataClassContainsFunctions") fun suppressed() {}
    override fun toString() = ""
    @JvmName("x") override fun hashCode() = 0
    operator fun plus(o: Names) = this
    infix fun and(o: Names) = this
    inline fun inl() {}
    suspend fun sus() {}
    private fun priv() {}
    tailrec fun tail(n: Int): Int = if (n == 0) 0 else tail(n - 1)
    fun to() {}
    fun To() {}
    fun toto() {}
    fun ato() {}
    companion object { fun inCompanion() {} }
    class Nested { fun nested() {} }
    inner class Inner { fun inner() {} }
    object Obj { fun obj() {} }
    val p get() = run { fun local() {} }
    init { fun local() {} }
    fun withLocal() { fun local() {} }
}

data class `Back Ticked`(val x: Int) { fun f() {} }
data object DataObject { fun f() {} }
data interface DataInterface { fun f() }
data enum class DataEnum { A { fun inEntry() {} }; fun f() {} }
private data class Private(val x: Int) { fun f() {} }
data class Generic<T>(val t: T) { fun f() {} }
class Outer { data class Inner(val x: Int) { fun f() {} } }
fun local() { data class Local(val x: Int) { fun f() {} } }
val literal = object { data class InLiteral(val x: Int) { fun f() {} } }
@Suppress("DataClassContainsFunctions") data class Suppressed(val x: Int) { fun f() {} }
data class Empty(val x: Int) {}
data class NoBody(val x: Int)
data class Nested2(val x: Int) { data class Deeper(val y: Int) { fun g() {} }; fun f() {} }
