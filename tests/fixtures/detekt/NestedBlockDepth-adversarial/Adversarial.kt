package fixtures.nestedblockdepth.adversarial

// allowedDepth is 1: a function is reported as soon as anything nests two deep.

open class Base(val a: Any? = null) {
    open fun run(block: () -> Unit) = block()
}

fun take(vararg a: Any?): Any? = a

// --- `if` as a branch

fun elseIfOnly(a: Int) {
    if (a == 1) {
    } else if (a == 2) {
    } else if (a == 3) {
    } else {
    }
}

fun elseBlockIf(a: Int) {
    if (a == 1) {
    } else {
        if (a == 2) {
        }
    }
}

fun elseLabeledIf(a: Int) {
    if (a == 1) {
    } else l@ if (a == 2) {
    }
}

fun elseAnnotatedIf(a: Int) {
    if (a == 1) {
    } else @Suppress("unused") if (a == 2) {
    }
}

fun thenIf(a: Int) {
    if (a == 1) if (a == 2) if (a == 3) println()
}

fun thenIfElse(a: Int) {
    if (a == 1) if (a == 2) println() else println() else if (a == 3) println() else println()
}

fun elseWhen(a: Int) {
    if (a == 1) {
    } else when (a) {
        else -> 1
    }
}

fun thenTry(a: Int) {
    if (a == 1) try {
    } finally {
    }
}

fun thenLoop(a: Int) {
    if (a == 1) for (i in 1..2) println()
}

fun elseElvisIf(a: Int?) {
    if (a == 1) {
    } else a ?: if (a == 2) 1 else 2
}

fun emptyThenElseIf(a: Int) {
    if (a == 1) else if (a == 2) println()
    if (a == 1) ; else if (a == 2) println()
}

// --- loops

fun loopBodyIf(list: List<Int>) {
    for (i in list) if (i > 0) println()
    while (list.isEmpty()) if (list.size > 1) println()
    do if (list.size > 1) println() while (list.isEmpty())
}

fun loopBlockIf(list: List<Int>) {
    for (i in list) {
        if (i > 0) println()
    }
}

fun doBlockIf(list: List<Int>) {
    do {
        if (list.size > 1) println()
    } while (list.isEmpty())
}

fun loopBodyLoop(list: List<Int>) {
    for (i in list) for (j in list) println()
}

fun labeledLoops(list: List<Int>) {
    outer@ for (i in list) inner@ while (true) break@outer
}

fun loopRangeIf(a: Boolean, list: List<Int>) {
    for (i in if (a) list else emptyList()) println()
}

fun whileConditionIf(a: Boolean) {
    while (if (a) true else false) println()
}

fun doConditionIf(a: Boolean) {
    do println() while (if (a) true else false)
}

fun loopBodyIfElseIf(list: List<Int>) {
    for (i in list) if (i > 0) println() else if (i < 0) println() else println()
}

// --- when and try

fun whenSubjectIf(a: Boolean) {
    when (if (a) 1 else 2) {
        else -> 1
    }
}

fun whenSubjectVal(a: Boolean) {
    when (val x = if (a) 1 else 2) {
        else -> x
    }
}

fun whenConditionIf(a: Boolean) {
    when {
        if (a) true else false -> 1
        else -> 2
    }
}

fun whenOnly(a: Int) {
    when (a) {
        1 -> println()
        else -> println()
    }
}

fun whenElseIf(a: Int) {
    when (a) {
        1 -> println()
        else -> if (a > 1) println()
    }
}

fun tryCatchIf(a: Int) {
    try {
    } catch (e: Exception) {
        if (a > 1) println()
    }
}

fun tryFinallyIf(a: Int) {
    try {
    } finally {
        if (a > 1) println()
    }
}

fun tryOnly() = try {
    1
} catch (e: Exception) {
    2
} finally {
}

fun tryExpressionInIf(a: Int) {
    if (try { a > 1 } catch (e: Exception) { false }) println()
}

// --- the scope functions

fun runIf(a: Int) {
    run {
        if (a > 1) println()
    }
}

fun runOnly() {
    run {
        println()
    }
}

fun runNewlineLambda(a: Int) {
    run
    {
        if (a > 1) println()
    }
}

fun runParensNewlineLambda(a: Int) {
    run()
    {
        if (a > 1) println()
    }
}

fun infixRun(a: Int) {
    a run {
        if (a > 1) println()
    }
}

fun infixRunDeep(a: Int) {
    a run {
        if (a > 1) {
            if (a > 2) println()
        }
    }
}

infix fun Int.run(block: () -> Unit) = block()

fun thisRun(a: Int) {
    this.run {
        if (a > 1) println()
    }
}

fun Base.superRun(a: Int) {
    object : Base() {
        fun f() {
            super.run {
                if (a > 1) println()
            }
        }
    }
}

fun safeRun(a: Int?) {
    a?.run {
        if (this > 1) println()
    }
}

fun notNullRun(a: Int?) {
    a!!.run {
        if (this > 1) println()
    }
}

fun annotatedLambdaRun(a: Int) {
    run @Suppress("unused") {
        if (a > 1) println()
    }
}

fun runParenthesizedLambda(a: Int) {
    run({
        if (a > 1) println()
    })
}

fun runParenthesizedLambdaDeep(a: Int) {
    run({
        if (a > 1) {
            if (a > 2) println()
        }
    })
}

fun runNamedArgument(a: Int) {
    run(block = {
        if (a > 1) println()
    })
}

fun parenthesizedCallee(a: Int) {
    (run) {
        if (a > 1) {
            if (a > 2) println()
        }
    }
}

fun runTwice(a: Int) {
    run { }
    run { }
    1.let { }.let { }
}

fun withArgumentIf(a: Boolean) {
    with(if (a) 1 else 2) {
    }
}

fun withArgumentIfNoLambda(a: Boolean) {
    with(if (a) 1 else 2, {
    })
}

fun letReceiverIf(a: Boolean) {
    (if (a) 1 else 2).let {
    }
}

fun letReceiverCall(a: Boolean) {
    take(if (a) { if (a) 1 else 2 } else 3).let {
    }
}

fun applyChain(a: Int) {
    a.apply { }.also { if (a > 1) { if (a > 2) println() } }.apply { if (a > 1) println() }
}

fun useIf(r: java.io.Closeable) {
    r.use {
        if (it.hashCode() > 1) println()
    }
}

fun forEachIf(list: List<Int>) {
    list.forEach {
        if (it > 1) println()
    }
}

fun forEachIndexedIf(list: List<Int>) {
    list.forEachIndexed { _, it ->
        if (it > 1) {
            if (it > 2) println()
        }
    }
}

fun forEachAnonymous(list: List<Int>) {
    list.forEach(fun(it: Int) {
        if (it > 1) {
            if (it > 2) println()
        }
    })
}

fun forEachAnonymousFlat(list: List<Int>) {
    list.forEach(fun(it: Int) {
        if (it > 1) println()
    })
}

fun mapAnonymous(list: List<Int>) {
    list.map(fun(it: Int): Int {
        if (it > 1) {
            if (it > 2) println()
        }
        return it
    })
}

fun forEachReference(list: List<Int>) {
    list.forEach(::println)
    if (list.isEmpty()) println()
}

fun invokedLambda(a: Int) {
    {
        if (a > 1) {
            if (a > 2) println()
        }
    }()
}

fun lambdaInLambda(a: Int) {
    val f = {
        val g = {
            if (a > 1) println()
        }
    }
}

fun runInTemplate(a: Int) = "x ${run { if (a > 1) 1 else 2 }} y"

fun templateOnly(a: Int) = "x ${if (a > 1) 1 else 2} y ${when (a) { else -> 1 }}"

fun runInDefault(a: Int = run { if (true) 1 else 2 }) {
}

fun ifInDefault(a: Int = if (true) 1 else 2) {
    if (a > 1) println()
}

fun callsBackticked(a: Int) {
    `let` {
        if (a > 1) {
            if (a > 2) println()
        }
    }
}

fun `let`(block: () -> Unit) = block()

fun genericCall(a: Int) {
    run<Unit> {
        if (a > 1) println()
    }
}

fun constructorCall(a: Int) {
    Base(run { if (a > 1) 1 else 2 })
    Base(if (a > 1) { if (a > 2) 1 else 2 } else 3)
}

// --- supertype calls, delegation calls and annotations are not call expressions

fun superTypeCall(a: Int): Any {
    return object : Base(if (a > 1) 1 else 2) {
    }
}

fun superTypeCallRun(a: Int): Any {
    return object : Base(run { if (a > 1) 1 else 2 }) {
    }
}

fun superTypeCallNested(a: Int): Any {
    return object : Base(if (a > 1) { if (a > 2) 1 else 2 } else 3) {
    }
}

fun delegationCall(a: Int) {
    class Local(x: Any?) : Base(x) {
        constructor() : this(if (a > 1) { if (a > 2) 1 else 2 } else 3)
    }
}

fun localClassInit(a: Int) {
    class Local {
        val p = if (a > 1) { if (a > 2) 1 else 2 } else 3
    }
}

fun localClassAccessor(a: Int) {
    class Local {
        val p: Int
            get() {
                for (i in 1..2) {
                    for (j in 1..2) println()
                }
                return 1
            }
    }
}

fun byDelegate(a: Int) {
    val p by lazy {
        if (a > 1) { if (a > 2) 1 else 2 } else 3
    }
    val q by if (a > 1) lazy { 1 } else lazy { if (a > 2) 1 else 2 }
}

// --- which functions are looked at, and where they are reported

class Members(val a: Int) {
    val property = run { if (a > 1) { if (a > 2) 1 else 2 } else 3 }

    init {
        if (a > 1) { if (a > 2) println() }
    }

    constructor() : this(1) {
        if (a > 1) { if (a > 2) println() }
    }

    val anonymousInProperty = fun() {
        if (a > 1) { if (a > 2) println() }
    }

    val annotatedAnonymous = @Suppress("unused") fun() {
        if (a > 1) { if (a > 2) println() }
    }

    val suppressedAnonymous = @Suppress("NestedBlockDepth") fun() {
        if (a > 1) { if (a > 2) println() }
    }

    val labeledAnonymous = l@ fun() {
        if (a > 1) { if (a > 2) println() }
    }

    val anonymousInCall = take(
        // comment
        fun() {
            if (a > 1) { if (a > 2) println() }
        },
        /** doc */
        @Suppress("unused")
        fun() {
            if (a > 1) { if (a > 2) println() }
        },
        1 +
            // comment
            2,
        b@ fun() {
            if (a > 1) { if (a > 2) println() }
        }
    )

    val anonymousDocumented =
        /** doc */
        fun() {
            if (a > 1) { if (a > 2) println() }
        }

    val anonymousInLambda = run {
        // comment
        fun() {
            if (a > 1) { if (a > 2) println() }
        }
    }

    val anonymousLeftOfElvis =
        // comment
        fun() {
            if (a > 1) { if (a > 2) println() }
        } ?: 1

    val inAccessor: Int
        get() {
            fun local() {
                if (a > 1) { if (a > 2) println() }
            }
            return 1
        }

    operator fun plus(o: Int): Int {
        if (a > 1) { if (a > 2) println() }
        return o
    }

    infix fun <T : Any> T?.`with ticks`(o: Int): Int {
        if (a > 1) { if (a > 2) println() }
        return o
    }

    companion object {
        fun inCompanion(a: Int) {
            if (a > 1) { if (a > 2) println() }
        }
    }

    object Nested {
        fun inObject(a: Int) {
            if (a > 1) { if (a > 2) println() }
        }
    }

    interface I {
        fun abstractOne()
        fun withBody(a: Int) {
            if (a > 1) { if (a > 2) println() }
        }
    }
}

enum class E {
    A {
        override fun f(a: Int) {
            if (a > 1) { if (a > 2) println() }
        }
    };

    abstract fun f(a: Int)
}

fun outerShallow(a: Int) {
    fun local() {
        if (a > 1) println()
    }
    if (a > 1) println()
}

fun outerOfDeepLocal(a: Int) {
    fun local() {
        if (a > 1) { if (a > 2) println() }
    }
}

fun outerAddsUp(a: Int) {
    if (a > 1) {
        fun local() {
            if (a > 2) println()
        }
    }
}

fun outerOfHiddenLocal(a: Int) {
    take {
        fun local() {
            if (a > 1) { if (a > 2) println() }
        }
    }
}

fun expressionBodyIf(a: Int) = if (a > 1) 1 else if (a > 2) 2 else 3

fun expressionBodyIfDeep(a: Int) = if (a > 1) 1 else (if (a > 2) 2 else 3)

fun returnIf(a: Int): Int {
    return if (a > 1) 1 else if (a > 2) 2 else 3
}

fun binaryIf(a: Int): Int {
    return 1 + if (a > 1) 1 else 2 + if (a > 2) 2 else 3
}
