/** One line. */
package a.b

/**
 * A summary with `code`, a [Link], a [qualified.Link] and [a markdown](https://x.y/z) link.
 *
 * Escaped \[not a link\] and an `in [code] span` and a [`backticked`] one.
 * ```
 * val x = [1]
 * ```
 *     indented code
 *
 * @param p the parameter, see [Other.member]
 * @param q
 * @return something (in parentheses)
 * @throws IllegalStateException when [p] is bad
 * @property prop a property
 * @constructor makes one
 * @see Other
 * @sample a.b.sample
 * @suppress
 * @author me
 */
class C(val p: Int, val q: Int) {
    /***/
    fun a() = Unit

    /** */
    fun b() = Unit

    /**
     */
    fun c() = Unit

    /**
     * Text
     *@param  x  odd spacing
     *   @return  x
     */
    fun d(x: Int) = x

    /** [fun] [object.class] [`a b`] [] [a.b.c] [ x ] */
    val e = 1

    /**
     * Inline `` double ` backticks `` and *emphasis* _under_ ~~strike~~.
     * A table | a | b |
     * - list [Item]
     * 1. numbered
     * > quote
     * <tag> &amp;
     */
    val f = 2
}

/** @param x first line
 *  continued */
fun g(x: Int) = x

/**
 * @see <a href="https://x.y">x</a>
 * @param T a type parameter
 * @receiver the receiver
 */
fun <T> T.h() = this
