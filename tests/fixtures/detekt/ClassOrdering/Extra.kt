// Cases beyond the Spec: which longest run detekt keeps when several are as long, where a
// finding starts, which bodies are checked.

class Ties {
    fun a() = 1
    val b = 1
    fun c() = 2
    val d = 2
}

class TiesWithCompanion {
    companion object { const val X = 1 }
    val a = 1
    fun b() = 1
    val c = 2
    constructor()
    fun d() = 2
    init { println() }
    constructor(x: Int)
}

class Descending {
    companion object
    fun method() = 1
    constructor()
    init { println() }
    val property = 1
}

class Alternating {
    fun f1() = 1
    val p1 = 1
    fun f2() = 2
    val p2 = 2
    fun f3() = 3
    val p3 = 3
    fun f4() = 4
}

class TwoCompanionsWorth {
    fun first() = 1
    companion object Named { fun inCompanion() = 1; val alsoInCompanion = 2 }
    val late = 1
    val later by lazy { 2 }
    var withAccessors: Int
        get() = 1
        set(value) { println(value) }
    fun last() = 2
}

class Starts {
    fun anchor() = 1

    /** A doc comment belongs to the property. */
    val documented = 1

    // A plain comment directly above belongs to it too.
    val commented = 2

    // This one is separated by a blank line.

    val separated = 3

    fun anchor2() = 2 // a trailing comment belongs to the line it is on
    val afterTrailing = 4

    @Suppress("unused")
    private val annotated = 5

    /* block */ val afterBlock = 6

    /**
     * Initializer with documentation.
     */
    init {
        println()
    }

    // Constructor with a comment.
    @Deprecated("no")
    constructor(x: Int)

    @JvmField val sameLineAnnotation = 7
    private lateinit var modifiers: String
    val `back ticked` = 8
    val String.extension: Int get() = length
    fun <T> generic(t: T) = t
    fun String.extensionFunction() = this
    fun `back ticked function`() = 9
    val trailing = 10
}

class Skipped {
    fun method() = 1
    class Nested
    object NotCompanion
    interface Inner
    enum class Kind { A }
    typealias Alias = Int
    annotation class Marker
    val property = 1
}

interface Contract {
    fun method()
    val property: Int
    companion object { const val C = 1 }
    fun another()
}

object Singleton {
    fun method() = 1
    val property = 1
    init { println() }
}

enum class Colour(val rgb: Int) {
    RED(1) {
        override fun describe() = "red"
        val shade = 1
    },
    GREEN(2) {
        override fun describe() = "green"
    };

    abstract fun describe(): String
    val hex = rgb.toString()
    companion object { val all = entries }
    fun last() = 1
}

enum class Plain { A, B; fun f() = 1; val p = 2 }

class WithObjectLiteral {
    val listener = object : Runnable {
        override fun run() = Unit
        val state = 1
        init { println() }
    }

    fun make() = object {
        fun method() = 1
        val property = 2
    }

    companion object {
        fun factory() = WithObjectLiteral()
        val instances = 0
        init { println() }
    }
}

class Outer {
    val fine = 1
    class Inner {
        companion object
        val late = 1
    }
    inner class Inner2 {
        fun method() = 1
        val late = 2
    }
    fun method() = 1
}

class OnlyUnordered {
    class A
    class B
}

class SuppressedMember {
    fun method() = 1

    @Suppress("ClassOrdering")
    val suppressed = 1
    val reported = 2
}

@Suppress("ClassOrdering")
class SuppressedClass {
    fun method() = 1
    val property = 1
}

class Long {
    val p1 = 1
    fun f1() = 1
    val p2 = 1
    fun f2() = 1
    constructor()
    val p3 = 1
    companion object
    fun f3() = 1
    init { println() }
    constructor(x: Int)
    fun f4() = 1
    val p4 = 1
}
