@file:Suppress("unused")

package cases.cognitive

// ---- detekt's own cases (CognitiveComplexMethodSpec, CognitiveComplexitySpec) ----

fun sumOfPrimes(max: Int): Int { // 7
    var total = 0
    next@ for (i in 1..max) { // +1
        for (j in 2 until i) { // +1 +1
            if (i % j == 0) { // +1 +2
                continue@next // +1
            }
        }
        println(i)
        total++
    }
    return total
}

fun divide(a: Int, b: Int): Int { // 1
    if (b != 0) {
        return a / b
    }
    return 0
}

fun add(a: Int, b: Int): Int { // 0: never reported
    return a + b
}

fun getWords(number: Int): String = when (number) { // 1
    1 -> "one"
    2 -> "a couple"
    3 -> "a few"
    else -> "lots"
}

class A {
    fun factorial(n: Int): Int = // 3
        if (n >= 1) n * this.factorial(n - 1) else 1
}

fun factorial(n: Int): Int = // 3
    if (n >= 1) n * factorial(n - 1) else 1

object O { fun factorial(i: Int): Int = i - 1 }

fun factorialOnObject(n: Int): Int = // 2
    if (n >= 1) n * O.factorial(n - 1) else 1

fun parse(args: Array<String>): Nothing = TODO()

fun shorthand(args: Array<String>) { // 0
    args.takeIf { it.size > 3 }?.let(::parse) ?: error("not enough arguments")
}

fun catches() { // 3
    try {
    } catch (e: IllegalArgumentException) {
    } catch (e: IllegalStateException) {
    } catch (e: Throwable) {}
}

fun nesting() { // 9
    try {
        if (true) { // +1
            for (i in 0..10) { // +2
                while (true) { // +3
                    // more code
                }
            }
        }
    } catch (e: Exception) { // +1
        do {} while (true) // +2
    }
}

fun lambdaNests() { run { if (true) {} } } // 2

fun localFunctionNests() { fun run() { if (true) {} } } // 2; `run` itself is never visited

fun objectLiteralBody() = object { // 0
    fun run() { if (true) {} } // inside an object literal: 0, never reported
}

fun makeRunnable(): Runnable { // 0
    return object : Runnable {
        override fun run() { if (true) {} }
    }
}

fun justNot(cond: Boolean) = !cond // 0

fun oneAnd(cond: Boolean) = !cond && !cond // 1

fun repeatedAnd(cond: Boolean) = !cond && !cond && !cond // 1

fun alternate(cond: Boolean) = !cond && !cond || cond // 2

fun alternateWithLikeBetween(cond: Boolean) { // 4
    if ( // +1
        !cond
        && !cond && !cond // +1
        || cond || cond // +1
        && cond // +1
    ) {}
}

fun negatedSimilar(cond: Boolean) { // 3
    if ( // +1
        !cond
        && !(cond && cond) // +2
    ) {}
}

fun negatedChain(cond: Boolean) { // 3
    if (
        !cond
        && !(cond && cond && cond)
    ) {}
}

fun everyNegatedChain(cond: Boolean) { // 5
    if (
        !cond
        && !(cond && cond && cond)
        || !(cond || cond)
    ) {}
}

fun elseCounts(condition: Boolean) { // 2
    if (condition) {
    } else {
    }
}

fun elseIfCounts(condition: Boolean) { // 2
    if (condition) {
    } else if (condition) {
    }
}

fun elseIfAndElse(condition: Boolean) { // 4
    if (condition) {
    } else if (condition) {
    } else if (condition) {
    } else {
    }
}

fun nestedElseIf(condition: Boolean) { // 39
    if (condition) {
        if (condition) {
            while (true) {
            }
        } else if (condition) {
            while (true) {
            }
        } else if (condition) {
            while (true) {
            }
        } else {
            while (true) {
            }
        }
    } else if (condition) {
        if (condition) {
            while (true) {
            }
        } else if (condition)
            while (true) {
            }
    } else {
        if (condition) {
            while (true) {
            }
        } else
            while (true) {
            }
    }
    if (condition) {
    }
}

// ---- recursion: which calls count ----

fun recursionArgs(a: Int, b: () -> Unit) { // 0: a trailing lambda counts twice, 1 + 2 != 2
    recursionArgs(1) { }
}

fun recursionLambdaOnly(a: Int, b: () -> Unit) { // 1: `{ }` alone counts as two arguments
    recursionLambdaOnly { }
}

fun recursionParenLambda(a: Int, b: () -> Unit) { // 1
    recursionParenLambda(1, { })
}

fun recursionWrongCount(a: Int) { // 0
    recursionWrongCount(1, 2)
}

fun recursionAsReceiver(a: Int): String { // 0: the call is the receiver of a qualified expression
    return recursionAsReceiver(a).toString()
}

fun String.recursionOnThis(a: Int): String { // 3: `this.`, `this@…` and `this?.` count, another receiver not
    this.recursionOnThis(a)
    this@recursionOnThis.recursionOnThis(a)
    "x".recursionOnThis(a)
    this?.recursionOnThis(a)
    return this
}

fun `back ticked`(a: Int) { // 1
    `back ticked`(a)
}

fun backticked(a: Int) { // 1: the backticks are not part of the name
    `backticked`(a)
}

fun recursionNamedArgs(a: Int, b: Int) { // 1
    recursionNamedArgs(b = 1, a = 2)
}

fun <T> recursionTypeArgs(a: T) { // 1
    recursionTypeArgs<T>(a)
}

fun recursionInLambda(a: Int) { // 1: no nesting for a recursive call
    run { run { recursionInLambda(a) } }
}

fun recursionInLocal(a: Int) { // 1: the local function is measured as part of this one
    fun local(a: Int) {
        local(a)
        recursionInLocal(a)
    }
}

// An anonymous function has no name; a call whose callee is not a name has none either, and the
// two "match".
val anonymous = fun(x: Int): Int { // 3
    if (x > 0) { // +1
        return (::add)(x, x) // not a recursion: two arguments
    }
    getFunction()(x) // +1
    (getFunction())(x) // +1
    getFunction().invoke(x)
    return add(x, x)
}

fun getFunction(): (Int) -> Int = { it }

val anonymousSimple = fun(x: Int) = if (x > 0) 1 else 2 // 2

// ---- jumps ----

fun jumps(list: List<Int>) {
    outer@ for (i in list) { // +1
        for (j in list) { // +2
            if (j == 1) break // +3
            if (j == 2) continue // +3
            if (j == 3) break@outer // +3 +1
            if (j == 4) continue@outer // +3 +1
        }
    }
    list.forEach {
        return@forEach // +1
    }
    list.forEach lit@{
        return@lit // +1
    }
    return
}

fun thisAndSuperLabels() { // 0: only return, break and continue with a label count
    val a = this@thisAndSuperLabels
    lbl@ run { }
}

// ---- if / else shapes ----

fun emptyBranches(a: Boolean) { // 5
    if (a) ; else print(1) // +1 +1
    if (a) else print(2) // +1 +1
    if (a) print(3) // +1
}

fun elseParenthesizedIf(a: Boolean, b: Boolean) { // 5: `else (if …)` is not an `else if`
    if (a) print(1) else (if (b) print(2) else print(3))
}

fun elseBlockIf(a: Boolean, b: Boolean) { // 5
    if (a) {
        print(1)
    } else {
        if (b) print(2) else print(3)
    }
}

fun ifAsExpression(a: Boolean, b: Boolean): Int {
    val x = if (a) 1 else if (b) 2 else 3 // +1 +1 +1
    return if (a) { if (b) 1 else 2 } else 3
}

fun ifInCondition(a: Boolean, b: Boolean) { // the inner `if` is in the condition: no nesting
    if (if (a) b else a) print(1)
}

fun ifInWhenAndLoops(x: Int, list: List<Int>) { // 14: the `else ->` after an `if` without `else` is the `when`'s
    when (x) {
        1 -> if (x > 0) print(1) else print(2)
        2 -> for (i in list) if (i > 0) print(i)
        else -> while (x > 0) do { print(x) } while (x > 1)
    }
}

fun whenSubjectAndConditions(x: Int, y: Int?) {
    when (val z = y ?: if (x > 0) 1 else 2) {
        in 1..2 -> print(z)
        is Int -> when {
            x > 0 && y != null -> print(1)
            x < 0 || y == null -> print(2)
            else -> print(3)
        }
    }
}

fun tryInside(x: Int) {
    for (i in 1..x) {
        try {
            if (i > 1) print(i)
        } catch (e: Exception) {
            if (i > 2) print(i)
        } finally {
            if (i > 3) print(i)
        }
    }
}

// ---- binary expressions: the outermost one takes all the `&&`/`||` below it ----

fun assignmentIsBinary(a: Boolean, b: Boolean) { // the assignment is the outermost binary
    var x = false
    x = a && b
    x = a && (b || a)
    x = (a && b) || (a && b)
    x = (a && b) && (a && b)
    x = a && b && run { a || b }
}

fun binaryAcrossLambda(a: Boolean, b: Boolean, list: List<Boolean>): Boolean { // operators in a lambda join the sequence
    return a && list.any { it && b } && b
}

fun binaryNotOutermost(a: Boolean, b: Boolean, list: List<Boolean>): Boolean { // each argument starts anew
    return listOf(a && b, a || b, a && b).any { it || a }
}

fun elvisAndComparison(a: Int?, b: Int?): Boolean {
    val x = a ?: b ?: 0
    return x > 1 == (a != null && b != null)
}

fun binaryTakesObjectLiteralFunctions(a: Boolean, b: Boolean): Any { // 2: the elvis reaches into the skipped function
    return null ?: object {
        fun f() = a && b || a
    }
}

fun objectLiteralFunctionsAlone(a: Boolean, b: Boolean): Any { // 2: only the initializer's `if` and `else` count
    return object {
        val p = if (a) 1 else 2
        fun f() = a && b || a
        fun g() { if (a) print(1) }
    }
}

fun defaultValues(a: Boolean = true && false, b: Int = if (a) 1 else 2) { // parameters are part of the function
}

fun stringTemplate(a: Boolean, b: Boolean) = "${if (a && b) 1 else 2}"

// ---- lambdas, functions, classes inside ----

fun lambdaKinds(a: Boolean, list: List<Int>) {
    list.forEach { if (a) print(it) } // +2
    list.forEach(fun(i: Int) { if (a) print(i) }) // anonymous function: +2
    val l = { if (a) print(1) } // +2
    val m = l@{ if (a) print(1) } // +2
    val n = (@Suppress("x") { if (a) print(1) }) // +2
}

fun localClass(a: Boolean) {
    class Local {
        fun member() { if (a) print(1) } // function nests: +2
        val p = if (a) 1 else 2 // +1 +1
        init { if (a) print(2) } // +1
    }
}

fun deepLocal(a: Boolean) {
    fun l1() {
        fun l2() {
            run { if (a) print(1) } // +4
        }
    }
}

class Outer {
    val inObjectLiteral = object : Runnable {
        override fun run() { // 4: reported (not inside a function); its local function is skipped
            if (true) print(1) else print(2)
            fun local() { if (true) print(3) }
            run { if (true) print(4) } // +2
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
}

interface WithDefault {
    fun abstractOne()
    fun withBody(a: Boolean) { if (a) print(1) }
}

enum class Kind {
    FIRST {
        override fun f(a: Boolean) { if (a) print(1) }
    };

    open fun f(a: Boolean) { while (a) print(2) }
}

// ---- braces as the body of an `if`, a loop or a `when` branch are a block, also behind annotations and a label ----

annotation class Ann

fun annotatedBlocks(x: Int, a: Boolean) {
    when (x) {
        1 -> @Ann { if (a) print(1) } // block: +2
        2 -> l@{ if (a) print(1) } // block: +2
        3 -> @Ann @Suppress("x") l@{ if (a) print(1) } // block: +2
        4 -> l@ @Ann { if (a) print(1) } // label first: a lambda, +3
        5 -> l1@ l2@{ if (a) print(1) } // two labels: a lambda, +3
        6 -> @Ann { -> if (a) print(1) } // an arrow: a lambda, +3
        7 -> (@Ann { if (a) print(1) }) // parentheses: a lambda, +3
        8 -> @Ann { y: Int -> if (a) print(y) }
        9 -> { -> if (a) print(1) }
        10 -> { y, z -> if (a) print(y + z) }
        else -> { if (a) print(1) }
    }
}

fun annotatedBlocksInIfAndLoops(x: Int, a: Boolean) {
    if (a) @Ann { if (a) print(1) } else lab@{ if (a) print(2) }
    for (i in 1..x) @Ann { if (a) print(i) }
    while (a) l@{ if (a) print(3) }
    do @Ann { if (a) print(4) } while (a)
    val v = @Ann { if (a) print(5) } // not a body: a lambda
}
