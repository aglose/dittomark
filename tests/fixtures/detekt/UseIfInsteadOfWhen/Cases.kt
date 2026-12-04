package whens

fun function1(): Boolean? {
    val x = null
    when (x) {
        null -> return true
        else -> return false
    }
}

fun function2(): Boolean? {
    val x = null
    when (x) {
        else -> return false
    }
}

fun function3(): Boolean? {
    val x = null
    when (x) {
        null -> return true
        3 -> return null
        else -> return false
    }
}

fun function4(): Boolean? {
    val x = null
    when (x) {
        null -> return true
        3 -> return null
    }
    return false
}

enum class Type {
    HYDRO,
    PYRO
}

fun select(t: Type) {
    when (val i = t.ordinal) {
        0 -> 1
        else -> 42
    }
}

fun noSubject(a: Int) = when {
    a > 1 -> "big"
    else -> "small"
}

fun twoConditions(a: Int) = when (a) {
    1, 2 -> "small"
    else -> "big"
}

fun elseFirst(a: Int) = when (a) {
    else -> "big"
    1 -> "small"
}

fun isAndIn(a: Any) {
    val x = when (a) {
        is String -> 1
        else -> 2
    }
    val y = when (a) {
        in listOf(1) -> 1
        else -> 2
    }
    val z = when (a) {
        !is String -> 1
        !in listOf(1) -> 2
    }
}

fun nested(a: Int, b: Int) = when (a) {
    1 -> when (b) {
        1 -> "one"
        2 -> "two"
        else -> "many"
    }
    else -> when {
        b > 0 -> if (a > 0) "x" else "y"
        else -> "z"
    }
}

fun guards(a: Any) = when (a) {
    is String if a.isNotEmpty() -> 1
    else -> 2
}

fun elseIf(a: Any) = when (a) {
    is String -> 1
    else if a is Int -> 2
}

fun twoElse(a: Int) = when (a) {
    else -> 1
    else -> 2
}

fun trailingComma(a: Int) = when (a) {
    1, -> "one"
    else -> "other"
}

fun blocks(a: Int) {
    when (a) {
        1 -> {
            println("one")
        }
        else -> {
            println("other")
        }
    }
    /** not a doc */
    when (a) { 1 -> Unit; else -> Unit }
    val l = { x: Int -> when (x) { 0 -> "zero" else -> "nonzero" } }
}

@Suppress("UseIfInsteadOfWhen")
fun suppressed(a: Int) = when (a) {
    1 -> "one"
    else -> "other"
}

fun destructured(p: Pair<Int, Int>) {
    when (val x = p.first) {
        0 -> Unit
        1 -> Unit
        else -> Unit
    }
}

fun annotatedSubject(a: Int) = when (@Suppress("x") val y = a) {
    1 -> "one"
    else -> "other"
}
