package a.b

/**
 * Inline `code` spans, a `multi
 * line` span, [Link] and [`not a link`] and `a [b] c`.
 * Escapes: \[ x \] y \\ \* \` z.
 * Trailing blanks before a break
 *    four spaces here after text
 *
 *    four spaces after a blank line
 *	tab right after the asterisk
 * a tab	inside, and 4    spaces inside
 *
 * @param p the `parameter`, see [Other.member]
 * @param q dotted
 * @param `r` backticked
 * @return `something` (in parentheses)
 * @see Other.One
 */
class C(val p: Int, val q: Int) {
    var a: Int = 0
        get() = field
        set(value) {
            field = value
        }

    var b: Int = 0
        set( value : Int ) { field = value }

    var c: Int = 0
        set(/* c */ value) { field = value }

    context(Int)
    fun f() = Unit

    context(Int) public fun g() = Unit

    /**    */
    fun h() = Unit

    /** a    */
    fun i() = Unit

    /** [x]    */
    fun j() = Unit

    /** x    \[y */
    fun k() = Unit

    /**
     * x
     */
    fun l() = Unit
}
