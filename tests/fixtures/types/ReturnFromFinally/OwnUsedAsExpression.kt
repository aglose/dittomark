package own2

class E : Exception()

fun letLast(x: Int) = x.let {
    try {
        "a"
    } finally {
        "b"
    }
}

fun forEachLast(list: List<Int>) {
    list.forEach {
        try {
            "a"
        } finally {
            "b"
        }
    }
}

fun ifStatement(c: Boolean) {
    if (c) try {
        "a"
    } finally {
        "b"
    }
}

fun ifValue(c: Boolean): String {
    val v = if (c) try {
        "a"
    } finally {
        "b"
    } else "c"
    return v
}

fun returned(): String {
    return try {
        "a"
    } finally {
        "b"
    }
}

fun argument() {
    println(try {
        "a"
    } finally {
        "b"
    })
}

fun assigned(): String {
    var s = ""
    s = try {
        "a"
    } finally {
        "b"
    }
    return s
}

fun whenBranch(i: Int): String {
    return when (i) {
        1 -> try {
            "a"
        } finally {
            "b"
        }
        else -> "c"
    }
}

fun unitExpressionBody(): Unit = try {
    "a"
} finally {
    "b"
}

fun lastStatementOfFun(): String {
    try {
        return "a"
    } finally {
        "b"
    }
}

fun nestedInTry(): String {
    return try {
        try {
            "a"
        } finally {
            "b"
        }
    } finally {
        "c"
    }
}

fun differentCatch(): Any = try {
    1
} catch (e: E) {
    "x"
} finally {
    2
}

fun noCatch(): Int = try {
    1
} finally {
    2
}

fun elvis(a: String?): String = a ?: try {
    "a"
} finally {
    "b"
}

fun receiver(): Int = (try {
    "a"
} finally {
    "b"
}).length

fun expectedLong(): Long {
    val x: Long = try {
        1
    } finally {
        2
    }
    return x
}

fun expectedAny(): Any {
    val x: Any = try {
        "a"
    } finally {
        "b"
    }
    return x
}

fun expectedNullable(): Int? {
    val x: Int? = try {
        1
    } finally {
        2
    }
    return x
}

fun expectedList(): List<Any> {
    val x: List<Any> = try {
        listOf(1)
    } finally {
        listOf(2)
    }
    return x
}

fun nullableFinally(a: String?): String? = try {
    "a"
} finally {
    a
}

fun nothingFinally(): String = try {
    "a"
} finally {
    throw E()
}

fun statementsInFinally(): String = try {
    "a"
} finally {
    val x = 1
    println(x)
}

fun assignmentInFinally(): String {
    var y = 0
    return try {
        "a"
    } finally {
        y = 1
    }
}

fun declarationLast(): String = try {
    "a"
} finally {
    val z = "x"
}

fun ifInFinally(c: Boolean): String = try {
    "a"
} finally {
    if (c) "x" else "y"
}

fun ifNoElseInFinally(c: Boolean): String = try {
    "a"
} finally {
    if (c) "x"
}

fun whenInFinally(c: Int): String = try {
    "a"
} finally {
    when (c) {
        1 -> "x"
        else -> "y"
    }
}

fun callInFinally(): String = try {
    "a"
} finally {
    "abc".trim()
}

fun callUnitInFinally(): String = try {
    "a"
} finally {
    println()
}

fun primitives(): Int = try {
    1 + 1
} finally {
    2 * 3
}

fun primitivesMixed(): Long = try {
    1L
} finally {
    2
}

val topLevel = try {
    "a"
} finally {
    "b"
}

class Props {
    val member = try {
        "a"
    } finally {
        "b"
    }
    val typed: CharSequence = try {
        "a"
    } finally {
        "b"
    }
    val lazyMember by lazy {
        try {
            "a"
        } finally {
            "b"
        }
    }
}

fun suppressedExpr(): String = try {
    "a"
} @Suppress("ReturnFromFinally") finally {
    "b"
}

fun nullLiteral(): String? = try {
    null
} finally {
    null
}

fun listFinally(): List<Int> = try {
    listOf(1)
} finally {
    listOf(2)
}

fun genericFinally(): List<String> = try {
    emptyList()
} finally {
    emptyList()
}

fun stringTemplate(a: Int): String = try {
    "a"
} finally {
    "$a"
}

fun inLambdaWithUnit(f: () -> Unit) {
    f()
}

fun lambdaUnit() {
    inLambdaWithUnit {
        try {
            "a"
        } finally {
            "b"
        }
    }
}

fun lambdaAny(f: () -> Any) {
    f()
}

fun lambdaAnyCall() {
    lambdaAny {
        try {
            "a"
        } finally {
            "b"
        }
    }
}
