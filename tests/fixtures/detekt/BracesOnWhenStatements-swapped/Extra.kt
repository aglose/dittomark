// Cases beyond the Spec: what makes a `when` multi-line, which braces count, where findings go.

fun lineBreaks(x: Int, a: Boolean, b: Boolean) {
    // A line break before the arrow does not make the `when` multi-line.
    when {
        a &&
            b -> println()
        else -> { println() }
    }
    // A line break between the arrow and the body does, also inside a comment.
    when (x) {
        1 -> // why
            println()
        else -> { println() }
    }
    when (x) {
        1 -> /* one
            two */ println()
        else -> { println() }
    }
    // A comment after the body is outside the branch.
    when (x) {
        1 -> println() // trailing
        else -> { println() } /* trailing */
    }
    // So is a semicolon, wherever it is.
    when (x) {
        1 -> println();
        else -> { println() };
    }
    when (x) {
        1 -> println()
        ;
        else -> { println() }
        ;
    }
    // A multi-line string or call in a body.
    when (x) {
        1 -> """
            text
        """
        else -> { "" }
    }
    when (x) {
        1 -> println(
            x
        )
        else -> { println() }
    }
    when (x) { 1 -> println(); 2 -> { println() } else -> { println(); println() } }
    when (x) { 1 -> println()
        2 -> { println() } }
}

fun braces(x: Int, a: Boolean) {
    // Empty blocks, with and without comments.
    when (x) {
        1 -> {}
        2 -> { /* nothing */ }
        3 -> { }
        else -> println()
    }
    when (x) {
        1 -> {}
        2 -> { println() }
        else -> println()
    }
    when (x) {
        1 -> {
        }
        2 -> {
            // nothing
        }
        else -> println()
    }
    // Lambdas as bodies.
    val f: (Int) -> Int = when (x) {
        1 -> { y -> y }
        2 -> { { y -> y } }
        3 -> { { 1 } }
        4 -> { l@{ 1 } }
        5 -> { { 1 }; }
        6 -> { { 1 }; { 2 } }
        else -> { -> 1 }
    }
    val g: (Int, Int) -> Int = when (x) {
        1 -> { y, z -> y + z }
        2 -> {
            { y, z -> y + z }
        }
        3 -> {
            { it }
        }
        else -> { _, _ -> 1 }
    }
    // Declarations and control flow in blocks.
    when (x) {
        1 -> { val y = 1 }
        2 -> { if (a) println() else println() }
        3 -> { return }
        else -> return
    }
    when (x) {
        1 -> {
            val y = 1
            println(y)
        }
        2 -> {
            println()
        }
        else -> {
            if (a) {
                println()
            }
        }
    }
}

fun shapes(x: Any?, a: Boolean): Int {
    when (x) {}
    when {}
    when (x) { else -> {} }
    when (x) { else -> { println() } }
    when (x) { else -> println() }
    when (val y = x) {
        is Int -> { println(y) }
        !is String -> println()
        in listOf(1) -> { println(); println() }
        !in listOf(2) -> println()
        null -> { }
        else -> { println() }
    }
    val v = when (x) { is Int -> 1; is String -> { 2 } else -> { 3 } }
    val w = when {
        a -> 1
        x == null -> {
            2
        }
        else -> 3
    }
    listOf(1).forEach {
        when (it) { 1 -> println(); else -> { println() } }
    }
    return when (x) {
        is Int ->
            1
        else ->
            2
    }
}

fun nested(x: Int, y: Int) {
    when (x) {
        1 -> when (y) { 1 -> println(); else -> { println() } }
        2 -> { when (y) { 1 -> { println() }; else -> { println() } } }
        else -> when (y) {
            1 -> println()
            else -> { println() }
        }
    }
    when (x) {
        1 -> when (y) {
            1 -> println()
            else -> println()
        }
        else -> println()
    }
}

@Suppress("BracesOnWhenStatements")
fun suppressedWhen(x: Int) {
    when (x) {
        1 -> { println() }
        else -> println()
    }
}

fun suppressedBranch(x: Int) {
    @Suppress("BracesOnWhenStatements")
    when (x) {
        1 -> { println() }
        else -> println()
    }
}

fun guards(x: Any, a: Boolean) {
    when (x) {
        is Int if a -> { println() }
        is String if x.isNotEmpty() -> println()
        else if a -> println()
        else -> { println(); println() }
    }
    // A line break inside a guard is before the arrow.
    when (x) {
        is String if
            x.isNotEmpty() -> { println() }
        else -> println()
    }
    when (x) {
        is Int if a ->
            println()
        else -> { println() }
    }
}
