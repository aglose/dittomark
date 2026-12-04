// Cases beyond the Spec: which functions are the data class's own, how names are compared and
// printed, where the finding goes.

data class Names(val x: Int) {
    fun to() = x
    fun toX() = x
    fun tomato() = x
    fun To() = x
    fun TO() = x
    fun asX() = x
    fun `to json`() = x
    fun `back ticked`() = x
    fun String.toExtension() = this
    fun String.extension() = this
    fun <T> generic(t: T) = t
    fun <T> T.toGeneric() = this
    fun fromX() = x
}

data class Modifiers(val x: Int) : Comparable<Modifiers> {
    override fun compareTo(other: Modifiers) = 0
    override operator fun equals(other: Any?) = true
    operator fun plus(other: Modifiers) = this
    operator fun invoke() = this
    infix fun and(other: Modifiers) = this
    private fun hidden() = x
    internal fun module() = x
    protected fun shielded() = x
    public fun open() = x
    suspend fun later() = x
    inline fun inlined(block: () -> Unit) = block()
    tailrec fun loop(): Int = loop()
    @Deprecated("no") fun annotated() = x
    @JvmName("renamed")
    fun multiLineAnnotated() = x
}

data class Documented(val x: Int) {
    /**
     * A doc comment does not move the finding: it is at the name.
     */
    fun documented() = x

    // Nor does a comment.
    fun commented() = x

    private
    fun splitAcrossLines() = x
}

data class Members(val x: Int) {
    val property = 1
    init { println() }
    constructor() : this(1)
    companion object {
        fun inCompanion() = 1
    }
    object Inner {
        fun inObject() = 1
    }
    class Nested {
        fun inNested() = 1
    }
    interface Api {
        fun inInterface()
    }
    data class NestedData(val y: Int) {
        fun inNestedData() = y
    }
    val lambda = { fun local() = 1 }
    fun withLocal() {
        fun local() = 1
        data class Local(val z: Int) {
            fun inLocal() = z
        }
    }
}

data class `Back Ticked`(val x: Int) {
    fun method() = x
}

data class Generic<T : Any>(val x: T) where T : Comparable<T> {
    fun method() = x
}

@Suppress("unused")
internal data class Annotated(val x: Int) {
    fun method() = x
}

data object Singleton {
    fun method() = 1
}

class NotData(val x: Int) {
    fun method() = x
}

enum class Kind { A; fun method() = 1 }

sealed interface Shape {
    data class Circle(val r: Int) : Shape {
        fun area() = r * r
    }
    data class Square(val s: Int) : Shape {
        fun toCircle() = Circle(s)
    }
}

data class Empty(val x: Int) {
}

data class NoBody(val x: Int)

@Suppress("DataClassContainsFunctions")
data class Suppressed(val x: Int) {
    fun method() = x
}

data class SuppressedMethod(val x: Int) {
    @Suppress("DataClassContainsFunctions")
    fun method() = x
    fun other() = x
}
