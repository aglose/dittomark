package indent.tabs

class Tabbed {
	val a = 1

	/**
	 * Doc with a space before the asterisk.
	 */
	fun f() {
		println()
	}

	/**
	* Doc without the space.
	*/
	fun g() {
		if (true) {
			println()
		}
	}

	/*
	 * Block comment.
	 */
	fun h(
		a: Int,
		b: Int,
	) {
		foo(
			1,
		)
		foo
			.bar()
	}

	 val spaceAfterTab = 1
 	val spaceBeforeTab = 1
    val spaces = 1
	    val tabThenSpaces = 1
		val twoTabs = 1

	fun <T, U> constraints()
		where T : Any,
		      U : Any {
	}

	fun <T, U> constraints2() where T : Any,
	                             U : Any {
	}

	fun lambdas() {
		foo.bar { a,
		          b ->
			1
		}
		foo.bar { a,
			b ->
			1
		}
		val s = """
			text
		""".trimIndent()
		val s2 = """
			text
			""".trimIndent()
		val s3 = """
            text
            """.trimIndent()
		val s4 = """
			text
    		""".trimIndent()
	}

	/**
	  * Two spaces before the asterisk.
	  */
	val twoSpaces = 1

	/**
	 * Tab then space, text after:
	 *	tabbed text
	 */
	val tabInDoc = 1

  	/**
  	 * Spaces before the tab.
  	 */
	val spacesBeforeTabDoc = 1

	fun where2() {
		when (1) {
			1 -> println()
			else ->
				println()
		}
	}
}

/**
 * Top-level doc.
 */
fun top() {
	println()
    println()
		println()
}
