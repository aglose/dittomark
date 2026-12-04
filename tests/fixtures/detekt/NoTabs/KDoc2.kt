package cases

/**
	 * Indented with a tab.
	 *
	 * @param	x	the x
	 * @return	something
	 */
fun a(x: Int) = x

/**
 *	Text after a tab: an indented code block.
 *
 *	@param	x	still code
 * Paragraph.
 *	@param	x	a tag again, for a paragraph is under way
 */
fun b(x: Int) = x

/**
 * A `code span that is not closed
 *	tab
	no asterisk	here
 *
 * end` after.
 */
fun c() = 1

/**
 * ```
 *	fenced
	*	fenced	
 * ```
 * @see	a
 * @see [a]	b
 * @since		1
 */
fun d() = 1

class K {
	/** One line	doc. */
	val a = 1

	/**
	 * @property	b	is b
	 */
	@Suppress("NoTabs")
	val b = 1

	/**
	 * Dangling doc comment.
	 */
}

@Suppress("NoTabs")
class S {
	/**
	 * Suppressed.
	 */
	fun f() {}
}
