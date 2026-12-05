package indent.strings

val a = """
    text
""".trimIndent()

val b = """
    text
    """.trimIndent()

val c =
    """
    text
    """.trimIndent()

val d =
    """
    text
""".trimIndent()

val e =
    """
        text
        """.trimIndent()

val f = """
    |text
    """.trimMargin()

val g = """
    |text
""".trimMargin()

val h = """
    >text
        """.trimMargin(">")

val i = """
    text
        """

val j = """
    text
        """.trim()

val k = """text
        """.trimIndent()

val l = """
    text""".trimIndent()

val m = """
    text
        """
    .trimIndent()

val n = """
    text
        """.trimIndent().length

val o = """
    text
        """.trimIndent().trim()

val p = """
    text
        """?.trimIndent()

val q = """

    """.trimIndent()

val r = """
    """.trimIndent()

val s = """
""".trimIndent()

val t = """
    ${a}
    $b
        """.trimIndent()

val u = """
    text
    ${
        a
    }
    """.trimIndent()

val v = """
    text ${
    a
        }
    """.trimIndent()

val w = "single ${
    a
}"

val x = "single ${
        a
    }"

val y = "single ${foo(
    1,
)}"

val z = """
    text
  """.trimIndent()

fun strings() {
    val a = """
        text
    """.trimIndent()
    val b = """
        text
        """.trimIndent()
    val c = """
        text
            """.trimIndent()
    val d = """
        text
""".trimIndent()
    val e =
        """
        text
        """.trimIndent()
    val f =
        """
        text
    """.trimIndent()
    val g =
        """
            text
            """.trimIndent()
    foo(
        """
        text
        """.trimIndent(),
    )
    foo(
        """
        text
    """.trimIndent(),
    )
    foo(
        """
        text
            """.trimIndent(),
    )
    foo("""
        text
    """.trimIndent())
    foo("""
        text
        """.trimIndent())
    foo(
        a = """
            text
        """.trimIndent(),
        b = """
            text
            """.trimIndent(),
        c =
            """
            text
            """.trimIndent(),
    )
    foo
        .bar(
            """
            text
            """.trimIndent(),
        )
    val h = foo(
        """
        text
        """.trimIndent(),
    )
    val i = "a" + """
        text
    """.trimIndent()
    val j = "a" +
        """
        text
        """.trimIndent()
    val k = """
        text
    """.trimIndent() + """
        text
        """.trimIndent()
    val l = listOf(
        """
        text
        """.trimIndent(),
        """
            text
            """.trimIndent(),
    )
    println(
        """
        text
        """
            .trimIndent()
    )
    if (true) {
        """
        text
        """.trimIndent()
    } else {
        """
        text
            """.trimIndent()
    }
    when (h) {
        1 -> """
            text
        """.trimIndent()
        2 -> """
            text
            """.trimIndent()
        3 ->
            """
            text
            """.trimIndent()
    }
    run {
        """
        text
        """.trimIndent()
    }
    val m = run {
        """
            text
            """.trimIndent()
    }
}

fun returned(): String {
    return """
        text
    """.trimIndent()
}

fun returned2(): String {
    return """
        text
        """.trimIndent()
}

fun returned3(): String {
    return """
        text
            """.trimIndent()
}

fun returned4(): String {
    if (true) {
        return """
            text
            """.trimIndent()
    }
    return foo(
        """
        text
        """.trimIndent(),
    )
}

fun returned5(): String {
    return (
        """
        text
        """.trimIndent()
    )
}

fun returned6(): String {
    return@returned6 """
        text
        """.trimIndent()
}

fun returned7(): String {
    return
    """
    text
    """.trimIndent()
}

fun returned8(): String {
    return /* comment */ """
        text
        """.trimIndent()
}

fun body() = """
    text
""".trimIndent()

fun body2() = """
    text
    """.trimIndent()

fun body3() =
    """
    text
    """.trimIndent()

fun body4() =
    """
    text
        """.trimIndent()

fun body5() =
    """
    text
""".trimIndent()

fun body6(): String = """
    text
    """.trimIndent()

fun body7() =  """
    text
    """.trimIndent()

fun body8() =	"""
    text
    """.trimIndent()

fun body9() = /* comment */ """
    text
    """.trimIndent()

fun body10() ="""
    text
    """.trimIndent()

fun body11() = foo("""
    text
    """.trimIndent())

fun body12() = "a" + """
    text
    """.trimIndent()

class S {
    fun body() = """
        text
    """.trimIndent()

    fun body2() = """
        text
        """.trimIndent()

    fun body3() =
        """
        text
        """.trimIndent()

    val prop = """
        text
    """.trimIndent()

    val prop2 = """
        text
        """.trimIndent()

    val prop3
        get() = """
            text
        """.trimIndent()

    val prop4
        get() = """
            text
            """.trimIndent()

    fun returned(): String {
        return """
            text
        """.trimIndent()
    }

    fun returned2(): String {
        return """
            text
            """.trimIndent()
    }

    val lambda = {
        """
        text
        """.trimIndent()
    }

    val lambda2 = { a: Int ->
        """
        text
    """.trimIndent()
    }
}

val atLineStart =
"""
text
""".trimIndent()

val atLineStart2 =
"""
    text
    """.trimIndent()

fun atLineStart3() {
    foo(
"""
text
""".trimIndent()
    )
    foo(
"""
text
        """.trimIndent()
    )
    val x =
"""
text
"""
    val y =
""
    val z =
"regular"
}

val mixed = """
    spaces
	tab
    """.trimIndent()

val mixed2 = """
	tab
	tab
	""".trimIndent()

val mixed3 = """
	tab
	tab
    """.trimIndent()

val mixed4 = """
    spaces
    	spaces then tab
    """.trimIndent()

val mixed5 = """
  two
	tab
    four
    """.trimIndent()

val mixed6 = """
    spaces
	tab
    """

val mixed7 = """
    spaces



    spaces
    """.trimIndent()

fun mixedInside() {
    val a = """
        spaces
		tabs
        """.trimIndent()
    val b = """
		tabs
		tabs
		""".trimIndent()
}

val dollars = $$"""
    text $${a}
    """.trimIndent()

val dollars2 = $$"""
    text
        """.trimIndent()

val blankLast = """
    text

    """.trimIndent()

val blankBeforeClosing = """
    text

""".trimIndent()

val trailingSpaces = """
    text
    """.trimIndent()

val templateLast = """
    $a
    ${a}""".trimIndent()

val templateBeforeClosing = """
    text
    ${a}
    """.trimIndent()

val templateOnClosingLine = """
    text
    ${""}""".trimIndent()

val nested = """
    ${
        """
        inner
        """.trimIndent()
    }
    """.trimIndent()

val nested2 = """
    ${"""
        inner
    """.trimIndent()}
""".trimIndent()

val singleLine = """text""".trimIndent()

val twoQuotes = """
    text ""
    """.trimIndent()

val extraQuotes = """
    text
    """"".trimIndent()

val concatenated = """
    a
    """.trimIndent() +
    """
    b
    """.trimIndent()

val inTemplate = "${
    """
    text
    """.trimIndent()
}"

val multilineRegular = "a" +
    "b" +
    "c"

val longTemplate = "a ${a +
    b} c"

val longTemplate2 = """
    a ${a +
        b} c
    """.trimIndent()

val longTemplate3 = """
    a ${
        foo(
            1,
        )
    } c
""".trimIndent()

val longTemplate4 = """
    a ${foo {
        1
    }} c
""".trimIndent()
