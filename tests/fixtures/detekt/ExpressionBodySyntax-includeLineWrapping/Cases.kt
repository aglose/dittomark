package cases

fun stuff(): Int {
    return 5
}

class Test {
    var b: Boolean
        get() {
            return true
        }
        set(value) {
            return
        }

    var b1: Boolean = false
        get
        set
    var b2: Boolean = false

    val c: Int get() { return 1 }

    var d: Int
        get() = 1
        set(value) { println(value) }
}

fun chain(): String {
    return StringBuilder().append(0).toString()
}

fun conditionals(): Int {
    return if (true) return 5 else return 3
}

fun conditionals2(): Int {
    return try { return 5 } catch (e: Exception) { return 3 }
}

fun multipleIf(): Boolean {
    if (true) return true
    return false
}

fun caller(): String {
    return callee("" as String? ?: return "")
}

fun callee(a: String): String = ""

fun multilineChain(): String {
    return StringBuilder()
        .append(1)
        .toString()
}

fun multilineWhen(arg: Int): Int {
    return when(arg) {
        0 -> 0
        else -> 1
    }
}

fun returnInWhen(): Pair<String, String>? {
    return Pair(
        first = "",
        second = when {
            true -> ""
            else -> return null
        }
    )
}

fun returnInWhenOneLine(a: Int): Int? {
    return listOf(when (a) { 1 -> 2; else -> return null }).first()
}

fun returnInWhenBlock(a: Int): Int? {
    return listOf(when (a) { 1 -> 2; else -> { return null } }).first()
}

fun multilineIf(arg: Int): Int {
    return if (arg == 0) 0
    else 1
}

// The line break is between `return` and the expression, not inside the expression.
fun breakAfterReturn(): Int {
    return
    5
}

fun breakAfterReturn2(): Int {
    return 5 +
        6
}

fun elvisLeft(a: Int?): Int {
    return a ?: 0
}

fun elvisReturnRight(a: Int?): Int {
    return (a ?: return 0) + 1
}

fun elvisReturnLeft(a: Int?): Int {
    return listOf((return 1) ?: 0).first()
}

fun elvisNested(a: Int?): Int {
    return run { a ?: return@run 1 }
}

fun labeled(): Int {
    return@labeled 5
}

fun labeledMultiline(): Int {
    return@labeledMultiline listOf(
        1
    ).first()
}

fun unit() {
    return
}

fun unitValue() {
    return Unit
}

fun lambdaBody(): () -> Int {
    return { 1 }
}

fun lambdaBodyMultiline(): () -> Int {
    return {
        1
    }
}

fun expressionBody() = 1

fun expressionBodyLambda() = { return 1 }

fun twoStatements(): Int {
    println()
    return 1
}

fun noReturn() {
    println()
}

fun empty() {
}

fun annotatedReturn(): Int {
    @Suppress("UNUSED") return 1
}

fun labeledStatement(): Int {
    label@ return 1
}

fun comments(): Int {
    // a comment
    return 1 // trailing
}

fun commentInside(): Int {
    return /* why
    not */ 1
}

fun commentInsideExpression(): Int {
    return listOf(1, /* why
    not */ 2).first()
}

fun stringMultiline(): String {
    return """
        text
    """
}

fun anonymousReturned(): () -> Int {
    return fun(): Int { return 1 }
}

fun anonymousReturnedWithComment(): () -> Int {
    return /* note */ fun() = 1
}

fun anonymousReturnedWithCommentAbove(): () -> Int {
    return // note
        fun() = 1
}

fun objectReturned(): Any {
    return object {}
}

fun local() {
    fun inner(): Int {
        return 1
    }
    val f = fun(): Int {
        return 2
    }
    val g = fun(): Int { return 3 }
    class L {
        val p: Int
            get() {
                return 4
            }
    }
}

interface I {
    fun withBody(): Int {
        return 1
    }
}

class Ctor {
    constructor() {
        return
    }

    init {
        return
    }
}

@Suppress("ExpressionBodySyntax")
fun suppressed(): Int {
    return 1
}

class SuppressedGetter {
    @Suppress("ExpressionBodySyntax")
    val p: Int
        get() {
            return 1
        }

    val q: Int
        @Suppress("ExpressionBodySyntax")
        get() {
            return 1
        }
}

fun semicolon(): Int {
    return 1;
}

fun whenSubject(a: Int): Int {
    return when (a) { else -> 1 }
}

fun tryMultiline(): Int {
    return try {
        1
    } catch (e: Exception) {
        2
    }
}

fun anonymousReturnedWithCommentOnOwnLine(): () -> Int {
    return
        // note
        fun() = 1
}

fun anonymousReturnedWithDocOnOwnLine(): () -> Int {
    return
        /** note */
        fun() = 1
}

fun anonymousReturnedWithDocMultiline(): () -> Int {
    return /** note
        */ fun() = 1
}

fun anonymousReturnedAdjacentComment(): () -> Int {
    return/* note
        */ fun() = 1
}

fun objectReturnedWithComment(): Any {
    return
        // note
        object {}
}

fun lambdaReturnedWithComment(): Any {
    return
        // note
        { 1 }
}

fun callReturnedWithDoc(): Any {
    return /** doc
        */ listOf(1)
}
