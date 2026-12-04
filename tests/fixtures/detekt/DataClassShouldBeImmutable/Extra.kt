// Cases beyond the Spec: where a finding starts (modifiers, annotations and bound comments
// included), which properties are the data class's own, how names are printed.

annotation class Marker

data class Parameters(
    var plain: Int,
    val readOnly: Int,
    private var hidden: Int,
    @Marker var annotated: Int,
    @Marker
    var annotatedAbove: Int,
    @field:Marker private var both: Int,
    vararg var many: Int,
    var withDefault: Int = 1,
    var `back ticked`: Int = 2,
)

data class CommentedParameters(
    /** A doc comment belongs to the parameter. */
    var documented: Int,
    // A comment directly above belongs to it too.
    var commented: Int, // a trailing comment belongs to the line it is on
    var afterTrailing: Int,
    /* block */ var afterBlock: Int,

    // separated by a blank line

    var separated: Int,
    /**
     * Multi-line documentation.
     */
    @Marker
    var documentedAndAnnotated: Int,
    val fine: Int, var sameLine: Int, /** doc */ var sameLineDocumented: Int,
)

data class Body(val x: Int) {
    var plain = 1
    val readOnly = 1
    lateinit var late: String
    private var hidden = 1
    var withSetter: Int = 1
        private set
    var withAccessors: Int
        get() = 1
        set(value) { println(value) }
    var delegated by kotlin.properties.Delegates.notNull<Int>()
    var String.extension: Int
        get() = length
        set(value) { println(value) }
    var `back ticked` = 2

    /** A doc comment belongs to the property. */
    var documented = 1

    // A comment directly above belongs to it too.
    var commented = 1

    // separated by a blank line

    var separated = 1

    val before = 1 // a trailing comment belongs to the line it is on
    var afterTrailing = 1

    @Marker var annotated = 1

    @Marker
    @JvmField
    var annotatedAbove = 1

    /* block */ var afterBlock = 1

    fun method() {
        var local = 1
        println(local)
    }

    init {
        var inInit = 1
        println(inInit)
    }

    companion object {
        var inCompanion = 1
    }

    object Inner {
        var inObject = 1
    }

    class Nested(var parameter: Int) {
        var inNested = 1
    }

    data class NestedData(var parameter: Int) {
        var inNestedData = 1
    }
}

data class Secondary(val x: Int) {
    constructor(a: Int, b: Int) : this(a + b)
}

data class `Back Ticked`(var x: Int)

data class Generic<T>(var x: T, val y: List<T>) {
    var z: T? = null
}

data class WithConstructorKeyword private constructor(var x: Int, val y: Int)

data class WithAnnotatedConstructor @Marker constructor(
    var x: Int,
)

data object Singleton {
    var x = 1
}

class NotData(var x: Int) {
    var y = 1
}

fun local() {
    data class Local(var x: Int) {
        var y = 1
    }
}

@Suppress("DataClassShouldBeImmutable")
data class Suppressed(var x: Int) {
    var y = 1
}

data class SuppressedMembers(@Suppress("DataClassShouldBeImmutable") var x: Int, var reported: Int) {
    @Suppress("DataClassShouldBeImmutable")
    var y = 1
    var alsoReported = 1
}
