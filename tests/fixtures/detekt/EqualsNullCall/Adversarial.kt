// Adversarial cases: nesting the rule does not descend into, odd argument shapes, every position.
package adversarial

@Target(AnnotationTarget.TYPE)
annotation class Ann(val v: Boolean)

class Holder(val b: Any) {
    // detekt does not look inside a call it reports: the call in the type argument's annotation
    // is not reported on its own.
    fun inTypeArgument() = b.equals<@Ann(b.equals(null)) Any>(null)
    // Not reported, so its annotation is looked into.
    fun inTypeArgumentNotReported() = b.equals<@Ann(b.equals(null)) Any>(b)
    val p = b.equals(null)
    val q get() = b.equals(null)
    init { b.equals(null) }
    companion object {
        fun c(x: Any) = x.equals(null)
    }
    inner class Inner { fun i() = b.equals(null) }
}

enum class E(val v: Boolean) {
    A("".equals(null)) {
        override fun f() = "".equals(null)
    };
    open fun f() = false
}

fun shapes(b: Any, c: Any?) {
    b.equals(null // trailing
    )
    b.equals(/** doc */ null)
    b.equals(
        // leading
        null
    )
    b.equals (null)
    b.equals<Any?> (null)
    c?.equals(null)?.equals(null)
    b.equals(null)!!
    listOf(1).map { it.equals(null) }
    val o = object { val x = b.equals(null) }
    class Local { init { b.equals(null) } }
    fun local() = b.equals(null)
    "${b.equals(null)} ${"${b.equals(null)}"}"
    b.let { equals(null) }
    b.equals(null).also { it.equals(null) }
    b.equals(l@ null)
    b.equals(nullx)
    b.equals(null,
    )
    with(b) { equals(null) }
    b.run { this.equals(null) }
    b.equals(if (true) null else null)
    b.equals(when { else -> null })
    b.equals(b.equals(null))
    b.equals(b.equals(null), true)
    b.equals<Any>(b.equals<Any>(null))
    (b.equals)(null)
    b.equals(null);b.equals(null)
}

fun defaults(b: Any, x: Boolean = b.equals(null)) = x
val top = "".equals(null)
val nullx: Any? = null
