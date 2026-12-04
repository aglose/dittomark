package cases

fun over() {
    val a = """

            over-indented after an empty line
            second
    """.trimIndent()
    val b = """

              x

              y
    """.trimIndent()
}

fun tabs() {
	val a = """
		one tab more
	""".trimIndent()
	val b = """
	too little
	""".trimIndent()
}

fun notAtStart() {
    foo(1, """
        content
    """.trimIndent())
    foo(2, """
    content
    """.trimMargin())
    foo(3, """
            content
            """.trimIndent())
    foo(4, """
        content
  """.trimIndent())
}

fun templates(x: Int) {
    val a = """
        ${
    x
        }
        tail $x
    """.trimIndent()
    val b = $$"""
        dollar $$x
    """.trimIndent()
    val c = $$"""
      dollar
    """.trimIndent()
    val d = """
        a "quote" and \ backslash
       less
    """.trimIndent()
}

fun unicode() {
    val a = """
        café 😀
      é less
    """.trimIndent()
    val b = """
   
        ok
    """.trimIndent()
    val c = """
　x
        ok
    """.trimIndent()
}

fun closing() {
    val a = """
        content
        """.trimIndent()
    val b = """
        content
""".trimIndent()
    val c = """
        content
    x""".trimIndent()
    val d = """  	
        content
    	  """.trimIndent()
    val e = """
    """.trimIndent()
}

fun safe() {
    val a = """
      safe call
    """?.trimIndent()
    val b = ("""
      parenthesized
    """).trimIndent()
    val c = """
      not a call
    """.trimIndent
}

class InClass {
    val p = """
      too little
    """.trimIndent()

    companion object {
        val q = """
                more
        """.trimIndent()
    }
}

fun suppressed() {
    @Suppress("MultilineRawStringIndentation")
    val a = """
  x
""".trimIndent()
    val b = @Suppress("MultilineRawStringIndentation") """
  x
""".trimIndent()
    val é = "😀"; val c = """
  x
""".trimIndent()
}

fun quotes() {
    val a = """
        ends with a quote
    """".trimIndent()
    val b = """"
        starts with a quote
    """.trimIndent()
    val c = """
        ${"nested " + """
            inner
        """.trimIndent()}
    """.trimIndent()
    val d = """
        x
    """.trimMargin().trimIndent()
    val e = """
        x
    """.trimIndent().trimMargin()
}
