package fixtures.safecast

fun negated(element: Int) {
    val cast = if (element !is Number) {
        null
    } else {
        element
    }
}

fun plain(element: Int) {
    val cast = if (element is Number) {
        element
    } else {
        null
    }
}

fun negatedNoBraces(element: Int) {
    val cast = if (element !is Number) null else element
}

fun plainNoBraces(element: Int) {
    val cast = if (element is Number) element else null
}

fun wrongCondition(element: Int) {
    val other = 3
    val cast = if (element == other) {
        element
    } else {
        null
    }
}

fun wrongElse(element: Int) {
    val cast = if (element is Number) {
        element
    } else {
        String()
    }
}

// --- more shapes ---

fun mixedBraces(element: Any) {
    val a = if (element is Number) { element } else null
    val b = if (element is Number) element else { null }
    val c = if (element !is Number) { null } else element
}

fun wrongWayRound(element: Any) {
    val a = if (element is Number) null else element
    val b = if (element !is Number) element else null
}

fun otherIdentifier(element: Any, other: Any) {
    val a = if (element is Number) other else null
    val b = if (element !is Number) null else other
}

fun noElse(element: Any) {
    if (element is Number) element
    if (element is Number) { element }
}

fun parenthesized(element: Any) {
    val a = if ((element is Number)) element else null
    val b = if (element is Number) (element) else null
    val c = if (element is Number) element else (null)
}

fun notANameReference(element: Any, holder: List<Any>) {
    val a = if (holder[0] is Number) holder[0] else null
    val b = if (holder.first() is Number) holder.first() else null
    val c = if (element.hashCode() is Number) element else null
}

class Receiver {
    val field: Any = 1

    fun onThis(): Any? {
        val a = if (this is Receiver) this else null
        val b = if (field is Number) field else null
        val c = if (this.field is Number) this.field else null
        return a ?: b ?: c
    }
}

fun backTicked(`an element`: Any) {
    val a = if (`an element` is Number) `an element` else null
}

fun moreInBlocks(element: Any) {
    val a = if (element is Number) {
        println()
        element
    } else {
        null
    }
    val b = if (element is Number) {
        element
    } else {
        println()
        null
    }
    val c = if (element is Number) {
    } else {
        null
    }
}

fun comments(element: Any) {
    val a = if (element is Number) {
        // a line comment
        element
    } else {
        /* a block comment */
        null
    }
    val b = if (element is Number) {
        /** a doc comment */
        element
    } else {
        null
    }
    val c = if (element is Number) {
        element
    } else {
        /** a doc comment */
        null
    }
    val d = if (element is Number) /* c */ element /* c */ else /* c */ null
    val e = if (element is Number) {
        element
        /** a trailing doc comment */
    } else {
        null
    }
}

fun nested(element: Any, flag: Boolean) {
    val a = if (flag) {
        if (element is Number) element else null
    } else {
        null
    }
    val b = if (flag) 1 else if (element is Number) element else null
    val c = if (flag) listOf(1).map { if (element is Number) element else null } else null
    val d = if (if (element is Number) element else null == null) 1 else 2
    val e = when {
        flag -> if (element is Number) element else null
        else -> null
    }
    val f = listOf(1).map { if (element is Number) element else null }
    val g = if (element is Number) element else null ?: if (element is String) element else null
}

fun asStatement(element: Any): Any? {
    if (element is Number) element else null
    return if (element !is String) null else element
}

fun genericTypes(element: Any) {
    val a = if (element is List<*>) element else null
    val b = if (element is Map<*, *>?) element else null
}

fun expressionBody(element: Any) = if (element is Number) element else null

val topLevel: Any = 1
val property = if (topLevel is Number) topLevel else null

fun withLabelsAndAnnotations(element: Any) {
    val a = if (element is Number) lbl@ element else null
    val b = if (element is Number) (@Suppress("x") element) else null
    val c = if (element is Number) element else null as Any?
}

@Suppress("SafeCast")
fun suppressed(element: Any) {
    val a = if (element is Number) element else null
}
