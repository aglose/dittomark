package cases

/**
 * This is just a regular kdoc block.
 *
 * Nothing to see here...
 */
val v = 2

/**
 * I am a KDoc block
 *
 * @deprecated oh no, this should not be here
 */
fun ohNo() { }

/**
 * Hello there
 *
 * @deprecated This thing is deprecated
 */
class Thing {
    /**
     * A thing you should not use
     *
     * @deprecated Do not use that
     */
    val doNotUseMe = 0

    /**
     * A constructor you should not use
     *
     * @deprecated Do not use that
     */
    constructor(something: String)

    var someProperty: Int
        get() = 10
        /**
         * Do not use this setter
         *
         * @deprecated Do not use it
         */
        set(value) { println(value) }

    var someProperty2: Int
        /**
         * Do not use this getter
         *
         * @deprecated Do not use it
         */
        get() = 10
        set(value) { println(value) }
}

/**
 * An annotation you should not use
 *
 * @deprecated Do not use that
 */
annotation class Ann()

/**
 * This alias is pointless, do not use it
 *
 * @deprecated Do not use this typealias
 */
typealias VeryString = String

// --- beyond the Spec -------------------------------------------------------------------------

/** @deprecated on the first line */
object OnFirstLine

/**@deprecated right after the opening */
object RightAfterOpening

/**
 * Two tags, two findings.
 * @deprecated one
 * @deprecated two
 */
object Twice

/**
 * Not a tag: it is not at the start of the line @deprecated here.
 * Not this tag: @Deprecated differs in case, and
 * @Deprecated is another tag
 * @deprecatedSince is another tag too
 * @deprecated
 */
object OnlyTheLast

/**
 * In a fenced code block it is code:
 * ```
 * @deprecated code
 * ```
 * In an indented one too:
 *
 *     @deprecated code
 *
 * And inside a code span that runs over the line: `code
 * @deprecated still code` done.
 */
object InCode

/**
 * After a paragraph, four spaces do not make a code block without a blank line:
 *     @deprecated a tag
 */
object IndentedTag

/**
 * A line without an asterisk is not where a tag starts:
   @deprecated not a tag
 */
object NoAsterisk

/**
 * @param x a
 * @deprecated after another tag
 * @return b
 */
fun afterOtherTags(x: Int) = x

@Suppress("x")
/**
 * The finding is at the declaration's start, which is the annotation here.
 * @deprecated x
 */
fun afterAnnotation() {}

// a comment first
/**
 * The declaration starts at the doc comment, not at the comment above it.
 * @deprecated x
 */
fun afterComment() {}

class Members(
    /** @deprecated a parameter */
    val p: Int,
    /** @deprecated another */ q: Int,
) {
    /** @deprecated an initializer */
    init {
    }

    /** @deprecated a companion */
    companion object {
    }

    /** @deprecated an enum */
    enum class E {
        /** @deprecated an entry */
        A,

        /** @deprecated another entry */
        B {
            /** @deprecated in an entry's body */
            val inEntry = 1
        },
    }

    /** @deprecated an interface */
    interface I

    /** @deprecated a function */
    fun f(
        /** @deprecated a function parameter */
        a: Int,
        b: (/** @deprecated a function type parameter */ x: Int) -> Unit,
    ) {
        /** @deprecated a local variable */
        val local = 1

        /** @deprecated a local function */
        fun localFun() {}

        /** @deprecated a destructuring declaration */
        val (c, d) = 1 to 2

        /** @deprecated a local class */
        class Local

        val lambda = { /** @deprecated a lambda parameter does not take it */ x: Int -> x }

        for (/** @deprecated a loop variable does not either */ i in 0..1) {
        }

        try {
        } catch (/** @deprecated a catch parameter does */ e: Exception) {
        }

        /** @deprecated an expression statement has no doc comment */
        println()
    }

    var withSetter: Int = 0
        set(/** @deprecated a setter parameter does not take it */ value) { field = value }

    val o = /** @deprecated before an object expression: the property's */ object {}
}

/** @deprecated a destructuring declaration at the top */
val (first, second) = 1 to 2

/** Nothing here. */
fun <T> generic() {}
