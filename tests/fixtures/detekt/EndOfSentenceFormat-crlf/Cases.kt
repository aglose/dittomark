package cases

/** Some doc */
class Test {
}

/** Some doc */
fun f(x: Int, y: Int, z: Int) =
    if (x == 0) y + z else x + y

class Test1 {
    /** Some doc */
    val test = 3

    /** Some doc */
    fun test() = 3

    /** Some doc-- */
    fun test2() = 3
}

/** Some doc */
fun test() = 3

/**
 * Something off abc@@
 */
class Test2 {
}

/**
 * This sentence is correct.
 *
 * This sentence doesn't matter
 */
class Test3 {
}

/**
 */
class Test4 {
}

/**
 * @configuration this - just an example (default: `150`)
 *
 * @active since v1.0.0
 */
class Test5 {
}

/**
 *
 * <noncompliant>
 * fun foo(): Unit { }
 * </noncompliant>
 *
 * <compliant>
 * fun foo() { }
 * </compliant>
 *
 */
class Test6 {
}

/**
 * < is the less-than sign --
 * ```
 * <code>this contains HTML, but doesn't start with a tag</code>
 * ```
 */
class Test7 {
}

/**
 * Something correct.
 */
class Test8 {
}

/**
 * Something correct?
 */
class Test9 {
}

/**
 * Something correct!
 */
class Test10 {
}

/**
 * Something correct:
 */
class Test11 {
}

/** http://www.google.com */
class Test12 {
}

/** Look here
http://google.com */
class Test13 {
}

/**
 * This sentence is correct invalid
 *
 * This sentence counts too, because it doesn't know where the other ends */
fun test5310() = 3

class Test5310 {
    /** This sentence is correct invalid
        This sentence counts too, because it doesn't know where the other ends */
    val test = 3
}

/**
 * This sentence is correct invalid
 *
 * This sentence counts too, because it doesn't know where the other ends
 */
class Test5310b

// --- beyond the Spec -------------------------------------------------------------------------

/***/
class Empty1

/** */
class Empty2

/**
 *
 */
class Empty3

/**
 *
 *
 * Starts late
 */
class StartsLate

/**No space*/
class NoSpace

/**No space.*/
class NoSpaceGood

/**
Without asterisks
 */
class NoAsterisks

/**
 * A colon before a blank line and a tag is not at the end:
 *
 * @param x the dollar sign of the pattern is not here
 */
fun colonThenTag(x: Int) = x

/**
 * A colon right before a tag is at the end:
 * @param x the pattern's dollar sign also matches before one final line break
 */
fun colonThenTagDirectly(x: Int) = x

/**
 * A colon before a section tag:
 * @property x likewise
 */
class ColonThenProperty(val x: Int)

/**
 * A colon before two blank lines:
 *
 *
 */
class ColonThenBlankLines

/**
 * Period inside.like this
 */
class PeriodInside

/**
 * Period before a tag<br>like this.<b>
 */
class PeriodBeforeTag

/**
 * Period at the end of a line.
 * and more
 */
class PeriodThenLine

/**
 * Trailing spaces after the period.   
 */
class TrailingSpaces

/**
 * Ends with an ellipsis…
 */
class Ellipsis

/**
 * Ends with a full-width period。
 */
class FullWidth

/**
 * Ends with a semicolon;
 */
class Semicolon

/**
 * Ends with a parenthesis.)
 */
class Parenthesis

/**
 * Ends with a quote."
 */
class Quote

/**
 * @param x only a tag
 */
fun onlyTag(x: Int) = x

/** @return only a tag on the first line */
fun onlyTagInline() = 1

/**@return the tag is the first child, so its text is the content */
fun tagFirstChild() = 1

/**@return the tag is the first child, so its text is the content.*/
fun tagFirstChildGood() = 1

/**@param x the subject is not content*/
fun tagFirstChildWithSubject(x: Int) = x

/**@param x.*/
fun tagFirstChildOnlyPeriod(x: Int) = x

/**@property x a section tag first: the default section is empty*/
class SectionTagFirst(val x: Int)

/**@constructor a section tag first: the default section is empty*/
class ConstructorTagFirst

/**@unknown not a known tag
 * and more lines of it
 */
class UnknownTagFirst

/**
 * @see Foo
 * Text after a tag belongs to the tag
 */
class TextAfterTag

/**
 * Text then
 * @see Foo.
 */
class TextThenTag

/**
 * <p>Html first</p> then text
 */
class Html

/**
 * <p
 * >Html tag closed on the next line
 */
class HtmlNextLine

/**
 * <>
 */
class HtmlEmpty

/**
 * <a>
 */
class HtmlShortest

/**
 * < a
 */
class HtmlUnclosed

/**
 * See https://example.com/path?query=1#fragment
 */
class Url

/**
 * See https://example.com/path|pipe
 */
class UrlBadChar

/**
 * See http://example.com:port/
 */
class UrlBadPort

/**
 * See http://example.com:8080/
 */
class UrlPort

/**
 * See htp://example.com
 */
class UrlUnknownProtocol

/**
 * See mailto:someone@example.com
 */
class UrlMailto

/**
 * See file:///tmp/foo
 */
class UrlFile

/**
 * See http:
 */
class UrlNothing

/**
 * See http://
 */
class UrlNoHost

/**
 * See http:relative/path
 */
class UrlOpaque

/**
 * See [a link](https://example.com)
 */
class MarkdownLink

/**
 * See https://example.com/%zz
 */
class UrlBadEscape

/**
 * See https://example.com/%20ok
 */
class UrlEscape

/**
 * See https://example.com/a[b]
 */
class UrlBrackets

/**
 * See https://example.com/?a[b]
 */
class UrlBracketsInQuery

/**
 * See https://exa_mple.com
 */
class UrlUnderscoreHost

/**
 * See https://user:pw@example.com/x
 */
class UrlUserInfo

/**
 * See https://[::1]:8080/x
 */
class UrlIpv6

/**
 * See https://[::g]/x
 */
class UrlBadIpv6

/**
 * See HTTPS://EXAMPLE.COM
 */
class UrlUpper

/**
 * See url:https://example.com
 */
class UrlPrefix

/**
 * See jar:file:/a.jar!/b
 */
class UrlJar

/**
 * See jar:file:/a.jar
 */
class UrlJarNoEntry

/**
 * See https://example.com/ü
 */
class UrlUnicode

/**
 * See ftp://example.com/a"b
 */
class UrlQuote

/**
 * See https://example.com/a#b#c
 */
class UrlTwoFragments

/**
 * See https://example.com
 * more text after
 */
class UrlNotLast

/**
 * The URL is the last word https://example.com
 *
 * @see Foo
 */
class UrlBeforeTag

/**
 * A code block does not end the sentence
 * ```
 * val x = 1. 
 * ```
 */
class CodeBlock

/**
 * A code block
 *
 *     indented. code
 *
 * after
 */
class IndentedCode

/**
 * A code span `with. a period` inside
 */
class CodeSpan

/**
 * A code span `over
 * lines. here` and on
 */
class CodeSpanLines

/**
 * A code span never closed `runs on
 * @param x swallowed
 */
fun unclosedSpan(x: Int) = x

/**
 * An escaped \. character
 */
class Escaped

/**
 * A [link]. after
 */
class Link

/**
 * Ends with a link [Foo]
 */
class LinkEnd

/**
 * Ends with a link and period [Foo].
 */
class LinkPeriod

/**
 * Parentheses (like this.)
 */
class Parens

/**
 * Tabs	are.	fine
 */
class Tabs

/**
 * Nested /* comment. */ inside
 */
class NestedComment

/**
 * Stars at the end **/
class StarsAtEnd

/** Question? */
class Question

/** Exclamation! */
class Exclamation

/** Colon: */
class Colon

/** Colon: then more */
class ColonInside

/** Version 1.0 */
class VersionNumber

/** e.g. this */
class Abbreviation

/**
 * - a list
 *     - nested. item
 */
class ListItems

/**
 *     Starts with an indented code block.
 */
class StartsWithCode

/**
 * ~~~
 * tildes. fenced
 * ~~~
 * after
 */
class TildeFence

/**
 * ```kotlin
 * val unclosed = 1. 
 */
class UnclosedFence

/**
 * Multiple
 *
 *
 *
 * blank lines
 */
class BlankLines

class Members(
    /** A parameter */
    val p: Int,
    /** Another. */
    q: Int,
) {
    /** An initializer */
    init {
    }

    /** A companion */
    companion object {
    }

    /** An enum */
    enum class E {
        /** An entry */
        A,

        /** Another entry. */
        B,
    }

    /** A function */
    fun f(
        /** A function parameter */
        a: Int,
    ) {
        /** A local variable */
        val local = 1

        /** A local function */
        fun localFun() {}

        /** A destructuring declaration */
        val (c, d) = 1 to 2
    }

    var withAccessors: Int
        /** A getter */
        get() = 1
        /** A setter */
        set(value) {}

    /** A secondary constructor */
    constructor() : this(1, 2)

    @Suppress("x")
    /** After an annotation */
    val afterAnnotation = 1
}

/** A type alias */
typealias Alias = Members

/** An object */
object Obj

/** An interface */
interface Iface
