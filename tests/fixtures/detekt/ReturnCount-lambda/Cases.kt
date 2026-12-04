package fixtures.returncount

fun noBody() = Unit

fun emptyBody() {}

fun expressionBody(x: Int): Int = if (x > 1) return 1 else if (x > 2) return 2 else return 3

fun ifGuard(x: Int): Int {
    if (x < 4) return 0
    when (x) {
        5 -> println("x=5")
        4 -> return 4
    }
    return 6
}

fun ifGuardWithBody(x: Int): Int {
    if (x < 4) {
        println("x x is less than 4")
        return 0
    }
    when (x) {
        5 -> println("x=5")
        4 -> return 4
    }
    return 6
}

fun tooComplicatedGuard(x: Int): Int {
    if (x < 4) {
        println("x x is less than 4")
        if (x < 2) {
            println("x is also less than 2")
            return 1
        }
        return 0
    }
    when (x) {
        5 -> println("x=5")
        4 -> return 4
    }
    return 6
}

fun elvisGuard(x: Int?): Int {
    val y = x ?: return 0
    when (x) {
        5 -> println("x=5")
        4 -> return 4
    }
    return 6
}

fun ifGuardNotFirst(x: Int): Int {
    when (x) {
        5 -> println("x=5")
        4 -> return 4
    }
    if (x < 4) return 0
    return 6
}

fun elvisGuardNotFirst(x: Int?): Int {
    when (x) {
        5 -> println("x=5")
        4 -> return 4
    }
    val y = x ?: return 0
    return 6
}

fun interleaved(a: Int?, b: Int?): Int {
    val first = a.toString()
    if (a == null) return 0
    val second = b.toString()
    if (b == null) return 1
    return first.length + second.length
}

fun annotatedGuard(a: Int?, b: Int?, c: Int?): Int {
    if (a == null) return 0
    @Suppress("DEPRECATION")
    if (b == null) return 1
    if (c == null) return 2
    return a + b + c
}

var x = 1
fun multipleGuards(a: Int?, b: Any?, c: Int?, d: Int?) {
    if(a == null) return
    val models = b as? Int ?: return
    val position = c?.takeIf { it != -1 } ?: return
    x = d ?: return
    if(b !is String) {
        println("b is not a String")
        return
    }

    return
}

open class A {
    open fun a(list: List<Int>) {

    }
}

class SuperFirst : A() {
    override fun a(list: List<Int>) {
        super.a(list)

        if (list.isEmpty()) return
        if (list.contains(-1)) return
        if (list.contains(-2)) return
        if (list.contains(-3)) return
    }
}

class SuperBetween : A() {
    override fun a(list: List<Int>) {
        if (list.isEmpty()) return
        if (list.contains(-1)) return
        super.a(list)
        if (list.contains(-2)) return
        if (list.contains(-3)) return
    }
}

class SuperLast : A() {
    override fun a(list: List<Int>) {
        if (list.isEmpty()) return
        if (list.contains(-1)) return
        if (list.contains(-2)) return
        if (list.contains(-3)) return

        super.a(list)
    }
}

fun threeReturns(x: Int): Int {
    when (x) {
        5 -> println("x=5")
        4 -> return 4
        3 -> return 3
    }
    return 6
}

fun twoReturns(x: Int): Int {
    when (x) {
        5 -> println("x=5")
        4 -> return 4
    }
    return 6
}

fun test(x: Int): Int {
    when (x) {
        5 -> println("x=5")
        4 -> return 4
        3 -> return 3
    }
    return 6
}

fun factorial(x: Int): Int {
    when (x) {
        5 -> println("x=5")
        4 -> return 4
        3 -> return 3
    }
    return 6
}

fun fac(x: Int): Int {
    when (x) {
        5 -> println("x=5")
        4 -> return 4
        3 -> return 3
    }
    return 6
}

fun fansOfFactorial(x: Int): Int {
    when (x) {
        5 -> println("x=5")
        4 -> return 4
        3 -> return 3
    }
    return 6
}

fun withInnerObject(x: Int): Int {
    val a = object {
        fun test2(x: Int): Int {
            when (x) {
                5 -> println("x=5")
                else -> return 0
            }
            return 6
        }
    }
    when (x) {
        5 -> println("x=5")
        else -> return 0
    }
    return 6
}

fun withTwoInnerObjectsExceeded(x: Int): Int {
    val a = object {
        fun test2(x: Int): Int {
            val b = object {
                fun test3(x: Int): Int {
                    when (x) {
                        5 -> println("x=5")
                        else -> return 0
                    }
                    return 6
                }
            }
            when (x) {
                5 -> println("x=5")
                else -> return 0
            }
            return 6
        }
    }
    when (x) {
        5 -> println("x=5")
        4 -> return 4
        3 -> return 3
        else -> return 0
    }
    return 6
}

fun labeledFromLambda(name: String): List<Int> {
    return listOf(name)
        .flatMap {
            if (it.isEmpty()) return@flatMap emptyList<Int>()
            return@flatMap listOf(it[0].code)
        }
}

fun explicitLabel() {
    listOf(1, 2, 3, 4, 5).forEach lit@{
        if (it == 3) return@lit
        if (it == 4) return@lit
    }
    return
}

class B : A() {
    var data: ByteArray = ByteArray(0)

    fun scoped(): ByteArray? {
        val data = data
        if (data.isEmpty()) return null
        if (data.contains(-1)) return null
        if (data.contains(-2)) return null
        if (data.contains(-3)) return null
        return data
    }

    override fun equals(other: Any?): Boolean {
        if (this === other) return true
        if (other !is B) return false
        if (!data.contentEquals(other.data)) return false
        return true
    }

    fun `back ticked`(x: Int): Int {
        if (x == 1) return 1
        if (x == 2) return 2
        return 3
    }

    val property: Int
        get() {
            if (data.isEmpty()) return 1
            if (data.size == 1) return 2
            return 3
        }
}

// --- more shapes ---

fun selfLabeled(x: Int): Int {
    if (x == 1) return@selfLabeled 1
    if (x == 2) return@selfLabeled 2
    return@selfLabeled 3
}

fun labeledInLambdaToFunction(list: List<Int>): Int {
    list.forEach {
        if (it == 1) return@labeledInLambdaToFunction 1
        if (it == 2) return@labeledInLambdaToFunction 2
    }
    return 3
}

inline fun unlabeledInLambda(list: List<Int>): Int {
    list.forEach {
        if (it == 1) return 1
        if (it == 2) return 2
    }
    return 3
}

fun nestedLambdas(list: List<List<Int>>): Int {
    list.forEach outer@{ inner ->
        inner.forEach {
            if (it == 1) return@forEach
            if (it == 2) return@outer
        }
        if (inner.isEmpty()) return@outer
    }
    run { return@run }
    return 3
}

fun nestedNamed(x: Int): Int {
    fun inner(y: Int): Int {
        if (y == 1) return 1
        if (y == 2) return 2
        return 3
    }
    return inner(x)
}

fun anonymousInside(x: Int): Int {
    val f = fun(y: Int): Int {
        if (y == 1) return 1
        if (y == 2) return 2
        return 3
    }
    val g = fun(y: Int): Int = y
    return f(x)
}

val topLevelAnonymous = fun(y: Int): Int {
    if (y == 1) return 1
    if (y == 2) return 2
    return 3
}

fun accessorInLocalObject(x: Int): Int {
    val o = object {
        val p: Int
            get() {
                if (x == 1) return 1
                return 2
            }

        init {
            run { return@run }
        }
    }
    return o.p
}

fun lambdaInNestedFunInLambda(list: List<Int>): Int {
    list.forEach {
        fun local(): Int {
            if (it == 1) return 1
            if (it == 2) return 2
            return 3
        }
        if (it == 3) return@forEach
    }
    return 1
}

fun returnsInExpressions(x: Int?): Int {
    val a = x ?: return 1
    val b = if (a > 1) a else return 2
    val c = try { b } catch (e: Exception) { return 3 } finally { println() }
    return a + b + c
}

fun guardVariants(a: Int?, b: Int?, list: List<Int>): Int {
    val (p, q) = Pair(a ?: return 0, b ?: return 1)
    if (p > q) return 2
    return 3
}

fun guardWithElse(a: Int?): Int {
    if (a == null) return 0 else println()
    if (a == 1) return 1
    return 2
}

fun guardLabeledStatement(a: Int?): Int {
    lbl@ if (a == null) return 0
    if (a == 1) return 1
    return 2
}

fun guardReturnInCondition(a: Int?): Int {
    if (a ?: return 0 > 1) return 1
    if (a == 1) return 2
    return 3
}

fun guardNestedLambdaFirst(list: List<Int>): Int {
    if (list.isEmpty()) {
        list.forEach { return@forEach }
        return 0
    }
    if (list.size == 1) return 1
    return 2
}

fun guardParenthesizedElvis(a: Int?): Int {
    val b = a ?: (return 0)
    if (b == 1) return 1
    return 2
}

fun guardElvisInArgument(a: Int?): Int {
    println(a ?: return 0)
    if (a == 1) return 1
    return 2
}

fun guardSafeSuper(a: Int?): Int {
    super.hashCode().toString()
    if (a == 1) return 1
    if (a == 2) return 2
    return 3
}

fun guardEmptyThen(a: Int?): Int {
    if (a == null) {
    }
    if (a == 1) return 1
    if (a == 2) return 2
    return 3
}

fun guardMultiAnnotated(a: Int?, b: Int?): Int {
    @Suppress("A") @Suppress("B") if (a == null) return 0
    @Suppress("C") val c = b ?: return 1
    @Suppress("D") println()
    if (c == 1) return 2
    return 3
}

fun guardElseIf(a: Int?): Int {
    if (a == null) return 0 else if (a == 1) return 1
    if (a == 2) return 2
    return 3
}

fun guardBlockNotLast(a: Int?): Int {
    if (a == null) {
        return 0
        println()
    }
    if (a == 2) return 2
    return 3
}

fun guardWhen(a: Int?): Int {
    when (a) {
        null -> return 0
    }
    if (a == 2) return 2
    return 3
}

fun guardAssignment(a: Int?): Int {
    var b: Int
    b = a ?: return 0
    b += a ?: return 1
    return b
}

fun guardOnlyGuards(a: Int?): Int {
    if (a == null) return 0
    if (a == 1) return 1
    if (a == 2) return 2
    if (a == 3) return 3
}

fun guardThrowIsNotReturn(a: Int?): Int {
    if (a == null) throw IllegalStateException()
    if (a == 1) return 1
    if (a == 2) return 2
    return 3
}

class Ctor {
    constructor(a: Int) {
        if (a == 1) return
        if (a == 2) return
        return
    }

    init {
        run {
            if (true) return@run
            if (true) return@run
            return@run
        }
    }
}

interface WithDefault {
    fun m(x: Int): Int {
        if (x == 1) return 1
        if (x == 2) return 2
        return 3
    }

    fun abstractOne(x: Int): Int
}

/** Documented. */
@Suppress("unused")
private suspend inline fun <reified T> String.complex(x: Int): Int {
    if (x == 1) return 1
    if (x == 2) return 2
    return 3
}

@Suppress("ReturnCount")
fun suppressed(x: Int): Int {
    if (x == 1) return 1
    if (x == 2) return 2
    return 3
}
