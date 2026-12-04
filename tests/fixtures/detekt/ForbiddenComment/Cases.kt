// TODO: a comment at the top of the file
package cases

import kotlin.collections.List // FIXME: trailing an import

// TODO: I need to fix this.
// TODO I need to fix this.
// FIXME: I need to fix this.
// FIXME I need to fix this.
// STOPSHIP: I need to fix this.
// STOPSHIP I need to fix this.
//TODO: no space
// todo: lower case
// TODO : a space before the colon
// two of them TODO: and FIXME: on one line
// all three STOPSHIP: TODO: FIXME:
// TODO: twice TODO:

/*
 TODO: I need to fix this.
 */

/*TODO: I need to fix this.*/

/**
 * TODO: I need to fix this.
 */
class A {
    /**
     * TODO: I need to fix this.
     */
}

/*
 * TODO: I need to fix this.
 */
class B

/* TO
DO: split over lines */

/* nested /* TODO: inside */ comment */

fun code() {
    val a = "// TODO: in a string"
    val b = """
        /* FIXME: in a raw string */
    """
    val c = "${ /* STOPSHIP: in a template */ a }"
    println(a + b + c) // TODO: trailing code
    /* FIXME: before code */ println()
    println(/* STOPSHIP: inside code */)
}

/**/
/***/
/** */
/** TODO: one line */
/**TODO: one line, no space*/
/**     TODO: four spaces is code */
/** TODO: */
/**
 TODO: no asterisk
 */
/**
    TODO: no asterisk, indented
 */
/**

 * TODO: after a blank line
 */
/**
 * Summary.
 *
 * TODO: in a second paragraph
 */
/**
 * Summary.
 * @param x TODO: in a tag is not looked at
 * @return FIXME: nor here
 */
/**
 * @param x TODO: first thing is a tag
 */
/** @param x TODO: one line, first thing is a tag */
/**@param x TODO: tag right at the start */
/**@author TODO: tag right at the start */
/**@see TODO: the subject is dropped */
/**@see Foo TODO: after the subject */
/**@return[x] TODO: a link after a tag without subject */
/**
 * Summary TODO: here
 * @param x and FIXME: there
 */
/**
 * Class.
 * @property a TODO: describe a
 * @property b plain
 * @param c FIXME: not looked at
 * @constructor STOPSHIP: constructor section
 * continued TODO: still the constructor tag
 * @return FIXME: a second tag in that section
 */
/**
 * @constructor first thing
 * @property TODO: the subject
 * @property a.b.c FIXME: qualified subject
 * @property [a] STOPSHIP: bracketed subject
 */
/**
 * @PROPERTY a TODO: upper case tag
 * @Constructor FIXME: mixed case tag
 * @unknown STOPSHIP: unknown tag
 */
/**
 * Text @property a TODO: not at the beginning of the line
 */
/**
 * Code span `TODO: in code` and after.
 * Code span over lines `FIXME: starts
 * STOPSHIP: goes on` end.
 */
/**
 * Unclosed span `TODO: starts
 FIXME: no asterisk here
 * STOPSHIP: asterisk again
 */
/**
 * Fenced:
 * ```
 * TODO: in a fence
 * ```
 * FIXME: after the fence
 */
/**
 * Fenced with language:
 * ```kotlin
 * val x = 1 // TODO: in kotlin
 * ```
 * ~~~
 * FIXME: tildes
 * ~~~
 */
/**
 * Paragraph
 *     TODO: indented but still paragraph
 *
 *     FIXME: indented code block
 * STOPSHIP: back to text
 */
/**
 * - list
 *      - TODO: nested list
 */
/**
 * Link [TODO:] and [todo] and [a.b] and [x](TODO:) and \[TODO:\]
 * Parens (TODO:) and (FIXME: x)
 */
/**
 * Ends with stars TODO: **/
/** * TODO: asterisk on the first line */
/**
 ** TODO: two asterisks
 *** FIXME: three
 */
/**
 * TODO:
 */
/**
 * @suppress
 * TODO: continues the tag
 */
/**
 * @sample a.b.Sample TODO: after
 * @throws IllegalStateException FIXME: when
 * @exception `quoted name` STOPSHIP: when
 */
/**
 * First.
 * @property a one
 *
 * TODO: blank line, then text: still the property tag
 */
/**
 * Tabs:
 *	TODO: after a tab
 *
 *	FIXME: after a tab and a blank line
 */

class Members {
    // TODO: in a class
    val a = 1 // FIXME: trailing a property

    /** TODO: KDoc of a function */
    fun f() {
        // STOPSHIP: in a function
    }

    /**
     * Doc.
     * @property x TODO: property section in a nested doc
     */
    class Nested(val x: Int)
}

// --- suppression ---

@Suppress("ForbiddenComment")
fun suppressed() {
    // TODO: inside a suppressed function
}

// TODO: above a suppressed function
@Suppress("ForbiddenComment")
fun suppressedBelow() = Unit

/** TODO: KDoc of a suppressed function */
@Suppress("ForbiddenComment")
fun suppressedDoc() = Unit

/* TODO: block above a suppressed function */
@Suppress("ForbiddenComment")
fun suppressedBlock() = Unit

// TODO: above, with a blank line: not bound

@Suppress("ForbiddenComment")
fun suppressedBlank() = Unit

// TODO: first of two lines
// second line
@Suppress("ForbiddenComment")
fun suppressedTwoLines() = Unit

@Suppress("ForbiddenComment")
val suppressedTrailing = 1 // TODO: trailing a suppressed property

@Suppress("ForbiddenComment")
val suppressedTrailingBlock = 1 /* TODO: trailing block */ /* FIXME: second trailing block */

@Suppress("ForbiddenComment")
val suppressedNextLine = 1
// TODO: on the next line: not part of it

val notSuppressed = 1 // TODO: trailing, then bound above?
@Suppress("ForbiddenComment")
val suppressedAfterTrailing = 2

fun localDeclarations() {
    // TODO: above a local variable is not bound
    @Suppress("ForbiddenComment")
    val a = 1

    /** TODO: a doc comment above a local variable is */
    @Suppress("ForbiddenComment")
    val b = 2

    // TODO: above a local function is bound
    @Suppress("ForbiddenComment")
    fun local() = Unit

    @Suppress("ForbiddenComment")
    val c = 3 // TODO: trailing a local variable

    println(1) // TODO: same line as code, then a declaration
    @Suppress("ForbiddenComment")
    fun local2() = Unit

    println(2)// TODO: right against the code
    @Suppress("ForbiddenComment")
    fun local3() = Unit

    println(3) /* a */ /* TODO: second on the line */
    @Suppress("ForbiddenComment")
    fun local4() = Unit

    @Suppress("ForbiddenComment")
    println(a + b + c) // TODO: after an annotated expression

    @Suppress("ForbiddenComment")
    println(/* TODO: inside an annotated expression */)
}

fun parameters(
    // TODO: above a parameter
    @Suppress("ForbiddenComment") a: Int,
    /** TODO: doc of a parameter */
    @Suppress("ForbiddenComment") b: Int,
    @Suppress("ForbiddenComment") c: Int, // TODO: after the comma
    @Suppress("ForbiddenComment") d: Int // TODO: trailing the last parameter
) = a + b + c + d

class SuppressedMembers {
    @Suppress("ForbiddenComment")
    val p: Int
        // TODO: above a getter
        get() = 1

    val q: Int
        // TODO: above a suppressed getter
        @Suppress("ForbiddenComment")
        get() = 1

    @Suppress("ForbiddenComment")
    companion object {
        // TODO: in a suppressed companion
    }

    // TODO: above an initializer
    @Suppress("ForbiddenComment")
    init {
    }

    // TODO: above a constructor
    @Suppress("ForbiddenComment")
    constructor()
}

enum class SuppressedEntries {
    // TODO: above an entry
    @Suppress("ForbiddenComment")
    A,

    @Suppress("ForbiddenComment")
    B, // TODO: after an entry's comma

    @Suppress("ForbiddenComment")
    C // TODO: trailing the last entry
}

val lambdas = listOf(
    {
        // TODO: first in a lambda
        @Suppress("ForbiddenComment")
        fun inLambda() = Unit
    },
    { // TODO: on the brace's line
        @Suppress("ForbiddenComment")
        fun inLambda() = Unit
    },
    { x: Int -> // TODO: after the arrow
        @Suppress("ForbiddenComment")
        fun inLambda() = x
    },
    {
        // TODO: first in a lambda, before a variable
        @Suppress("ForbiddenComment")
        val v = 1
    },
)

val arguments = listOf(
    // TODO: above a function that is an argument
    @Suppress("ForbiddenComment") fun() = Unit,
    /** TODO: doc above a function that is an argument */
    @Suppress("ForbiddenComment") fun() = Unit,
)

@Suppress("all")
// TODO: after the annotation
fun suppressedAll() = Unit

@Suppress("style")
fun suppressedSet() = Unit // TODO: trailing, suppressed by rule set

@Suppress("detekt:ForbiddenComment")
fun suppressedPrefixed() = Unit // TODO: trailing, with prefix

@SuppressWarnings("ForbiddenComment")
fun suppressedWarnings() = Unit // TODO: trailing, SuppressWarnings

@Suppress("Other")
fun suppressedOther() = Unit // TODO: trailing, another rule

// TODO: the last comment of the file

enum class MoreEntries {
    @Suppress("ForbiddenComment")
    A /* TODO: before the comma */,

    @Suppress("ForbiddenComment")
    B; // TODO: after the semicolon

    // TODO: above a member after the entries
    @Suppress("ForbiddenComment")
    fun member() = Unit
}

enum class MoreEntries2 {
    @Suppress("ForbiddenComment")
    A /* TODO: before the semicolon */;

    @Suppress("ForbiddenComment")
    fun member() = Unit; // TODO: after a member's semicolon
}

class TypeParameters<
    // TODO: above a type parameter
    @Suppress("ForbiddenComment") T
>

@Suppress("ForbiddenComment")
typealias Alias = Int // TODO: trailing a type alias

fun whenEntries(a: Int) = when (a) {
    // TODO: above a when entry
    1 -> 2 // FIXME: trailing a when entry
    else -> 3
}

fun destructuring(p: Pair<Int, Int>) {
    // TODO: above a destructuring declaration
    @Suppress("ForbiddenComment")
    val (a, b) = p

    /** TODO: doc above a destructuring declaration */
    @Suppress("ForbiddenComment")
    val (c, d) = p

    @Suppress("ForbiddenComment")
    val (e, f) = p // TODO: trailing a destructuring declaration
    println(a + b + c + d + e + f)
}

fun catches() {
    try {
    } catch (
        /** TODO: doc of a catch parameter */
        @Suppress("ForbiddenComment") e: Exception
    ) {
    }
    for (
        /** TODO: doc of a for parameter */
        @Suppress("ForbiddenComment") i in 0..1
    ) {
    }
    val f = {
            /** TODO: doc of a lambda parameter */
            @Suppress("ForbiddenComment") x: Int ->
        x
    }
}

val objectLiteral =
    // TODO: above an object literal
    @Suppress("ForbiddenComment") object {
    }

class WithAccessors {
    var p: Int = 0
        @Suppress("ForbiddenComment")
        get() = field // TODO: trailing a getter
        @Suppress("ForbiddenComment")
        set(
            /** TODO: doc of a setter parameter */
            value
        ) {
            field = value
        }
}

@Suppress("ForbiddenComment")
class WithBody { // TODO: after the opening brace
} // FIXME: after the closing brace

class Outer {
    @Suppress("ForbiddenComment")
    fun inner() {
    } // TODO: after a member's closing brace
    // FIXME: on the next line
}
