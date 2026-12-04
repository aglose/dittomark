package cases

fun kdocBefore(): Int {
    /** doc */
    return 1
}

fun kdocAfter(): Int {
    return 1
    /** doc */
}

fun kdocInLabel(): Int {
    return@kdocInLabel /** doc */ 1
}

fun localAccessor(): Int {
    val x: Int
        get() {
            return 1
        }
    return x
}

fun nestedWhenInAnonymous(a: Int): () -> Unit {
    return fun() { when (a) { 1 -> return } }
}

fun returnInWhenCondition(a: Int): Int {
    return when { (return 1) == a -> 2; else -> 3 }
}

fun returnInWhenGuard(a: Any): Int {
    return when (a) { is Int if (return 1) -> 2; else -> 3 }
}

fun returnAnnotatedInWhen(a: Int): Int {
    return when (a) { 1 -> @Suppress("x") return 2; else -> 3 }
}

fun returnLabeledInWhen(a: Int): Int {
    return when (a) { 1 -> l@ return 2; else -> 3 }
}

fun elvisParenthesized(a: Int?): Int {
    return a ?: (return 1)
}

fun elvisOnNextLine(a: Int?): Int {
    return a
        ?: 1
}

fun annotatedWrapped(): Int {
    return @Suppress("x")
    listOf(1).first()
}

fun objectWrapped(): Any {
    return object {
    }
}

fun stringTemplateNewlineEscape(): String {
    return "a\nb"
}

fun stringTemplateBlockWrapped(a: Int): String {
    return "${
        a
    }"
}

class WithInit {
    init {
        fun inInit(): Int {
            return 1
        }
    }

    constructor(a: Int) {
        fun inConstructor(): Int {
            return a
        }
    }

    val withSetter: Int = 0
        set(value) {
            return
        }
}

enum class En {
    A {
        override fun f(): Int {
            return 1
        }
    };

    abstract fun f(): Int
}

val anonymousInDefault = fun(a: () -> Int = fun(): Int { return 1 }): Int {
    return a()
}

val onOneLine: Int get() { return 1 }

val onTwoLines: Int get() { return listOf(
    1).first() }

fun returnThrow(): Int {
    return throw Exception()
}

fun returnReturn(): Int {
    return return 1
}

fun returnNestedElvis(a: Int?): Int {
    return run { a ?: return 1 }
}
