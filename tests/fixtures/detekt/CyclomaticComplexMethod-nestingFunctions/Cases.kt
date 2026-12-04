@file:Suppress("unused")

package cases.cyclomatic

// ---- detekt's own cases (CyclomaticComplexMethodSpec, CyclomaticComplexitySpec) ----

fun loops() { // 5
    for (i in 1..10) {}
    while (true) {}
    do {} while (true)
    (1..10).forEach {}
}

fun catches() { // 3
    try {} catch (e: IllegalArgumentException) {} catch (e: Exception) {} finally {}
}

fun nestedConditionals() { // 5
    try {
        while (true) {
            if (true) {
                when ("string") {
                    "" -> println()
                    else -> println()
                }
            }
        }
    } finally {
        // only catches count
    }
}

fun forEachOnly() { // 3
    for (i in 1..10) {}
    (1..10).forEach {}
}

// reports 1 - only if ignoreSingleWhenExpression = false
fun complexMethodWithSingleWhen1(i: Int) =
    when (i) {
        1 -> print("one")
        2 -> print("two")
        3 -> print("three")
        else -> print(i)
    }

// reports 1 - only if ignoreSingleWhenExpression = false
fun complexMethodWithSingleWhen2(i: Int) {
    when (i) {
        1 -> print("one")
        2 -> print("two")
        3 -> print("three")
        else -> print(i)
    }
}

// reports 1 - only if ignoreSingleWhenExpression = false
fun complexMethodWithSingleWhen3(i: Int): String {
    return when (i) {
        1 -> "one"
        2 -> "two"
        3 -> "three"
        else -> ""
    }
}

// reports 1 - only if ignoreSingleWhenExpression = false
fun complexMethodWithSingleWhen4(i: Int) = when (i) {
    1 -> "one"
    2 -> "two"
    3 -> "three"
    else -> ""
}

// reports 1
fun complexMethodWith2Statements(i: Int) {
    when (i) {
        1 -> print("one")
        2 -> print("two")
        3 -> print("three")
        else -> print(i)
    }
    if (i == 1) {
    }
}

fun singleWhenLabeledReturn(list: List<Int>) = list.map {
    fun inner(i: Int): String { // not visited: inside `singleWhenLabeledReturn`
        return when (i) {
            1 -> "one"
            else -> ""
        }
    }
    inner(it)
}

fun singleWhenInParentheses(i: Int): String { // a `return (when …)` is not a single `when`
    return (when (i) {
        1 -> "one"
        2 -> "two"
        3 -> "three"
        else -> ""
    })
}

fun singleWhenAfterComment(i: Int): String {
    // a comment is not a statement
    return when (i) {
        1 -> "one"
        2 -> "two"
        3 -> "three"
        else -> ""
    }
}

fun singleWhenWithDeclaration(i: Int): String {
    val j = i
    return when (j) {
        1 -> "one"
        2 -> "two"
        3 -> "three"
        else -> ""
    }
}

fun singleWhenAsLambdaBody(i: Int) = run { // the body is a call, not a `when`
    when (i) {
        1 -> "one"
        2 -> "two"
        3 -> "three"
        else -> ""
    }
}

fun simpleWhenEntries() {
    val map = HashMap<Any, String>()
    for ((key, value) in map) {
        when (key) {
            is Int -> print("int")
            is String -> print("String")
            is Float -> print("Float")
            is Double -> print("Double")
            is Byte -> print("Byte")
            is Short -> print("Short")
            is Long -> print("Long")
            is Boolean -> print("Boolean")
            else -> throw IllegalArgumentException("Unexpected type value")
        }
    }
}

fun objectLiteralWithOverrides(): List<Any> { // 1: the functions of the object literal do not count
    return object : List<Any> {
        override val size: Int get() = TODO("not implemented")

        override fun contains(element: Any): Boolean { // 0: never reported
            TODO("not implemented")
        }

        override fun containsAll(elements: Collection<Any>): Boolean {
            TODO("not implemented")
        }

        override fun get(index: Int): Any {
            TODO("not implemented")
        }

        override fun indexOf(element: Any): Int {
            TODO("not implemented")
        }

        override fun isEmpty(): Boolean {
            TODO("not implemented")
        }

        override fun iterator(): Iterator<Any> {
            TODO("not implemented")
        }

        override fun lastIndexOf(element: Any): Int {
            TODO("not implemented")
        }

        override fun listIterator(): ListIterator<Any> {
            TODO("not implemented")
        }

        override fun listIterator(index: Int): ListIterator<Any> {
            TODO("not implemented")
        }

        override fun subList(fromIndex: Int, toIndex: Int): List<Any> {
            TODO("not implemented")
        }
    }
}

fun safeNavigation() = null as? String ?: "" // 2

fun andOr() = if (true || true && false) 1 else 0 // 4

fun whileContinueBreak(i: Int) { // 6
    var j = i
    while (true) { // 1
        if (j == 5) { // 1
            continue // 1
        } else if (j == 2) { // 1
            break // 1
        } else {
            j += i
        }
    }
    println("finished")
}

fun nestingCall(i: Int) { // 2
    (1..10).forEach { println(it) }
}

fun withLocal(): String { // 3; with ignoreLocalFunctions 2
    fun local(flag: Boolean) = if (flag) "a" else "b"
    return local(true)
}

fun whenSimple() { // 4; with ignoreSimpleWhenEntries 2
    when (System.currentTimeMillis()) {
        0L -> println("Epoch!")
        1L -> println("1 past epoch.")
        else -> println("Meh")
    }
}

fun whenOneBlock() { // 4; with ignoreSimpleWhenEntries 2
    when (System.currentTimeMillis()) {
        0L -> {
            println("Epoch!")
        }
        1L -> println("1 past epoch.")
        else -> println("Meh")
    }
}

fun whenTwoBlocks() { // 4; with ignoreSimpleWhenEntries 3
    when (System.currentTimeMillis()) {
        0L -> {
            println("Epoch!")
            println("yay")
        }
        1L -> {
            println("1 past epoch!")
        }
        else -> println("Meh")
    }
}

fun whenTwoBlocksTwoSimple() { // 5; with ignoreSimpleWhenEntries 3
    when (System.currentTimeMillis()) {
        0L -> {
            println("Epoch!")
            println("yay!")
        }
        1L -> {
            println("1 past epoch.")
            println("yay?")
        }
        2L -> println("shrug")
        else -> println("Meh")
    }
}

// ---- more of each construct ----

annotation class Ann

fun whenEntryShapes(x: Int, a: Boolean) { // with ignoreSimpleWhenEntries only a plain `{ … }` body is a block
    when (x) {
        1, 2, 3 -> { print(1) }
        4 -> @Ann { print(2) }
        5 -> l@{ print(3) }
        6 -> { -> print(4) }
        7 -> ({ print(5) })
        in 8..9 -> if (a) { print(6) } else { print(7) }
        else -> {}
    }
    when {
    }
    when (x) {
        else -> print(8)
    }
}

fun whenWithGuardlessConditions(x: Any?) = when (x) {
    is Int, is Long -> 1
    null -> 2
    !in listOf(1) -> 3
    else -> 4
}

fun nestingFunctions(list: List<Int>, s: String?) {
    list.forEach { print(it) } // +1
    list.forEach({ print(it) }) // the lambda is in the parentheses: not counted
    list.forEach(::print)
    s?.let { print(it) } // +1
    s?.let { print(it) } ?: print("none") // +1 +1
    s.also { }.apply { }.run { } // +3
    with(s) { print(this) } // +1
    with(s, { print(this) })
    s.use { } // +1
    s.`let` { } // the callee is compared as written: not `let`
    s.isNotNull { } // +1
    s.ifNull { } // +1
    s.takeIf { true }
    list.map { it }.filter { it > 1 }
    list.forEach lit@{ print(it) } // +1
    list.forEach @Ann { print(it) } // +1
    list.forEach<Int> { print(it) } // +1
    let { } // +1
    this.let { } // +1
    run(fun() { }) // the anonymous function counts as a function: +1
    custom { }
    (list.forEach) { }
}

fun <T> T.use(block: () -> Unit) = block() // 2: its own name does not matter

fun <T> T.isNotNull(block: () -> Unit) = block()

fun <T> T.ifNull(block: () -> Unit) = block()

fun custom(block: () -> Unit) = block()

fun operators(a: Boolean, b: Boolean, c: Int?, list: List<Int>) {
    val x = a && b || a // +2
    val y = c ?: 0 // +1
    val z = a and b or a xor b // infix functions: nothing
    val w = if (!a) 1 else 2 // +1
    val v = c?.plus(1) // safe call: nothing
    val u = c!! + list[0] // nothing
    val t = "${if (a && b) 1 else 2}" // +2
    x.toString() + y + z + w + v + u + t
}

fun jumps(list: List<Int>) {
    outer@ for (i in list) { // +1
        for (j in list) { // +1
            if (j == 1) break // +2
            if (j == 2) continue // +2
            if (j == 3) break@outer // +2
            if (j == 4) continue@outer // +2
            if (j == 5) return // +1
        }
    }
    list.forEach { // +1
        return@forEach
    }
    throw IllegalStateException()
}

fun tryShapes() {
    try { print(1) } finally { print(2) } // nothing
    try { print(1) } catch (e: Exception) { print(2) } // +1
    val x = try { 1 } catch (e: IllegalStateException) { 2 } catch (e: IllegalArgumentException) { 3 } // +2
    try {
        try { print(1) } catch (e: Exception) { print(2) } // +1
    } catch (e: Exception) { // +1
        try { print(1) } catch (e: Exception) { print(2) } // +1
    }
}

fun defaultValues(a: Boolean = true && false, b: Int = if (a) 1 else 2, c: () -> Unit = { run { } }) { // parameters count
}

fun expressionBodyLambda(list: List<Int>) = { list.forEach { if (it > 1) print(it) } }

// ---- functions inside functions, classes and object literals ----

fun withLocals(a: Boolean) { // every function below adds 1 and what is in it; none is reported itself
    fun one() { if (a) print(1) } // +2
    fun two() { // +1
        fun three() { while (a) print(1) } // +2
    }
    val anonymous = fun() { if (a) print(1) } // +2
    val lambda = { if (a) print(1) } // +1: a lambda is not a function
    class Local {
        fun member() { if (a) print(1) } // +2
    }
}

fun withObjectLiterals(a: Boolean) {
    val o = object : Runnable {
        val p = if (a) 1 else 2 // +1: the rest of an object literal counts
        init { if (a) print(1) } // +1
        override fun run() { // nothing
            if (a) print(1)
            fun local() { if (a) print(2) }
            val inner = object : Runnable {
                override fun run() { if (a) print(3) }
            }
            class Local { fun member() { if (a) print(4) } }
        }
        val q = object : Runnable {
            val r = a && a // +1
            override fun run() { if (a) print(5) }
        }
        val l = { if (a) print(6) } // +1
        val f = fun() { if (a) print(7) } // a function in an object literal: nothing
    }
    if (a) print(8) // +1: after the literal things count again
    fun after() { if (a) print(9) } // +2
}

class Outer {
    val inObjectLiteral = object : Runnable {
        override fun run() { // 0: visited, but never reported
            if (true) print(1) else print(2)
        }
    }

    val inLambda = run {
        fun localInLambda(a: Boolean) { // reported: no function around it
            if (a) print(1)
        }
        1
    }

    val getter: Int
        get() {
            fun localInGetter(a: Boolean) { if (a) print(1) }
            return 1
        }

    init {
        fun localInInit(a: Boolean) { if (a) print(1) }
    }

    constructor(a: Boolean) {
        fun localInConstructor(a: Boolean) { if (a) print(1) }
    }

    companion object {
        fun inCompanion(a: Boolean) { if (a) print(1) }
    }

    fun `with a quoted name`(a: Boolean) { if (a) print(1) }

    /** A doc comment does not move the finding: it is at the name. */
    @Suppress("SomethingElse")
    private suspend inline fun <reified T> String?.generic(a: Boolean): T? = if (a) null else null

    @Suppress("CyclomaticComplexMethod")
    fun suppressed(a: Boolean) { if (a) print(1) }
}

interface WithDefault {
    fun abstractOne() // 1
    fun withBody(a: Boolean) { if (a) print(1) }
}

enum class Kind {
    FIRST {
        override fun f(a: Boolean) { if (a) print(1) }
    };

    open fun f(a: Boolean) { while (a) print(2) }
}

val anonymous = fun(x: Int): Int { // `<no name provided>`, reported at `fun`
    if (x > 0) return 1
    return 2
}

val anonymousAfterComment =
    // a comment
    fun(x: Int) = if (x > 0) 1 else 2

fun takesFunction(f: (Int) -> Int) = f(1)

val asArgument = takesFunction(fun(x: Int): Int { return if (x > 0) 1 else 2 })
