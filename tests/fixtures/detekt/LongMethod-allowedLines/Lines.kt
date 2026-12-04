package fixtures.longmethod

// Comments and blank lines are not code: 5 lines.
fun commentsDoNotCount() {
    println()
    // a comment

    /* a block
       comment */
    println()
    println() // trailing

}

// A doc comment's first and last line count: 4 + 2 = 6.
fun docCommentEdgesCount() {
    println()
    /**
     * A doc comment on a local declaration.
     * More of it.
     */
    val a = 1
    println()
}

// A doc comment on one line counts once: 5.
fun oneLineDocComment() {
    println()
    /** doc */
    val a = 1
    println()
}

// A doc comment that documents nothing still counts: 4 + 2 = 6.
fun danglingDocComment() {
    println()
    println()
    /**
     * dangling
     */
}

// A doc comment sharing its lines with code adds nothing: 5.
fun docCommentBesideCode() {
    println() /** doc
    more
    */ println()
    println()
}

// Every line of a raw string counts, blank ones too: 7.
fun rawString() {
    val s = """
        first

        last
    """
}

// 6: the raw string's lines, with a template in the middle.
fun rawStringWithTemplate(x: Int) {
    val s = """a
  $x

  ${x + 1}"""
}

// A template over several lines: `"a${`, `x`, `}b"` and the braces: 5.
fun templateOverLines(x: Int) {
    val s = "a${
        x
    }b"
}

// The same with one more line: 6.
fun templateOverLinesLong(x: Int) {
    val s = "a${
        x +
            1
    }b"
}

// An expression body: 6 lines.
fun expressionBody(a: Int) = listOf(
    a,
    a,
    a,
    a,
)

// An expression body: 5 lines.
fun expressionBodyOk(a: Int) = listOf(
    a,
    a,
    a,
)

// An expression body starting on the next line: 6.
fun expressionBodyNextLine(a: Int) =
    when (a) {
        1 -> 1
        2 -> 2
        3 -> 3
        else -> 4
    }

// Lines with only punctuation count: 6.
fun punctuation() {
    foo(
        1
    )
    ;
}

fun foo(a: Int) = a

// Annotations and labels on their own lines count: 6.
fun annotationsAndLabels() {
    @Suppress("unused")
    val a = 1
    loop@
    for (i in 1..2) { break@loop }
}

abstract class NoBody {
    abstract fun none()
    fun `back ticks`() {
        println()
        println()
        println()
        println()
    }
    val getter: Int
        get() {
            println()
            println()
            println()
            println()
            println()
            return 1
        }
}

// A lambda is not a function: its lines stay in the body. 7.
fun lambdaInside() {
    val f = {
        println()
        println()
        println()
    }
}
