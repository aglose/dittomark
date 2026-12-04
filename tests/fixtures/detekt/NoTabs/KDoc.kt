package probe

/**
	 * a1 leading tab before asterisk
 *	a2 tab right after asterisk
 * a3 tab	inside text
 * a4 trailing tab	
 * @param	x a5 tab after param tag
 * @param x	a6 tab after reference
 * @param x a7	tab in tag text
 * @return	a8 tab after return
 * @return a9	later
 * @see	Foo
 *		b1 two tabs
 * 	b2 space tab
 *     	b3 code block then tab
 * ```
 * c1	in fence
 *	c2
	 * c3
 * ```
 * d1 after fence	x
 *	 @param y tab then tag
 * [link]	after link
 * @author	me
 * @throws	Foo	when
 * @property	p	desc
 * @sample	foo.bar
 * @since	1.0
 * @suppress	
 * @unknown	x
 *	
 */
fun f(x: Int, y: Int) = x + y

/**	e1 tab right after start */
fun g() = 1

/** e2 text	*/
fun h() = 1

/*	block comment */
//	line comment
fun i() = 1 //	trailing
