// Cases beyond the Spec: what the callee and the single argument may look like.

open class Base {
    override fun equals(other: Any?): Boolean = super.equals(null)
    fun bare() = equals(null)
    fun onThis() = this.equals(null)
    fun onLabeledThis() = this@Base.equals(null)
    override fun hashCode() = 0
}

fun reported(a: String?, b: Any) {
    a?.equals(null)
    a!!.equals(null)
    b.equals( null )
    b.equals(
        null
    )
    b.equals(/* before */ null)
    b.equals(null /* after */)
    b.equals(null, )
    b.equals<Any>(null)
    (b).equals(null)
    b.toString().equals(null)
    b.equals(null).equals(null)
    b.equals(b.equals(null)).equals(null)
    println(b.equals(null))
    val x = if (b.equals(null)) 1 else 2
    val f = { b.equals(null) }
    "${b.equals(null)}"
}

fun notReported(a: String, b: Any) {
    b.equals(other = null)
    b.equals((null))
    b.equals(null as Any?)
    b.equals(null ?: a)
    a.equals(null, true)
    a.equals(null, ignoreCase = true)
    b.equals()
    b.equals { null }
    b.equals(null) { }
    b.`equals`(null)
    b.Equals(null)
    b.equal(null)
    b.contentEquals(null)
    b.equals("null")
    b.equals(Null)
    b.equals
    b::equals
    b == null
    b.equals(*null)
}

@Suppress("EqualsNullCall")
fun suppressed(b: Any) {
    b.equals(null)
}

fun suppressedStatement(b: Any) {
    @Suppress("EqualsNullCall")
    b.equals(null)
    @Suppress("EqualsNullCall")
    val x = b.equals(null)
}

fun Any.Equals(x: Any?) = false
fun Any.equal(x: Any?) = false
fun Any.contentEquals(x: Any?) = false
val Null = null
