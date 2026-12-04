@file:Suppress("UNUSED")

package adversarial

annotation class Ann

data class Triple3(val a: Int, val b: Int, val c: Int)

fun take(block: (Int) -> Unit) = block(1)
fun take2(block: (Int, Int) -> Unit) = block(1, 2)
fun takePair(block: (Pair<Int, Int>) -> Unit) = block(1 to 2)

fun positions(x: Int) {
    take { Trailing -> }
    take({ InParens -> })
    take(block = { NamedArgument -> })
    take(fun(Anonymous: Int) {})
    take label@{ Labeled -> return@label }
    take @Ann { AnnotatedLambda -> }
    val p = ({ Parenthesized: Int -> })
    val q = { Outer: Int -> { Inner: Int -> { Innermost: Int -> Outer + Inner + Innermost } } }
    val r = { Called: Int -> Called }(1)
    val s = "template ${listOf(1).map { InTemplate -> InTemplate }}"
    val t = listOf(1).map { First -> First }.filter { Second -> Second > 0 }.forEach { Third -> }
    val u = x.let { It -> It } ?: x.let { Elvis -> Elvis }
    val v = { -> 1 }
    val w = { }
    val y: (Int) -> Int = { it }
    return take { Returned -> }
}

fun destructuring() {
    takePair { (A, B) -> }
    takePair { (A: Int, B: Int) -> }
    takePair { (A, B): Pair<Int, Int> -> }
    takePair { (_, B) -> }
    takePair { (A, _) -> }
    takePair { (a, b), -> }
    takePair { (A) -> }
    val two = { (A, b): Pair<Int, Int>, (c, D): Pair<Int, Int> -> }
    val mixed = { First: Int, (second, Third): Pair<Int, Int>, fourth: Int -> }
    val triple = { (A, B, C): Triple3 -> }
    val multiline = { (
        Aa,
        Bb,
    ): Pair<Int, Int>,
        Cc: Int,
        ->
    }
}

fun types() {
    val a = { F: (Int) -> Unit -> }
    val b = { G: (Int) -> (Int) -> Unit, H: Int -> }
    val c = { I: @Ann Int -> }
    val d = { J: Map<String, List<Int>>, K: Int? -> }
    val e = { L: suspend () -> Unit -> }
    val f = { M: Int.() -> Unit -> }
    val g = { N
        : Int
        ->
    }
    val h = { /* c */ O /* c */ : /* c */ Int /* c */ -> }
    val i = { P, -> }
    val j = { Q: Int, -> }
}

fun names() {
    val a = { `Ticked`: Int -> }
    val b = { `ticked`: Int -> }
    val c = { `_`: Int -> }
    val d = { _: Int -> }
    val e = { __: Int -> }
    val f = { _a: Int -> }
    val g = { a_: Int -> }
    val h = { é: Int -> }
    val i = { aé: Int -> }
    val j = { a: Int -> }
    val k = { A: Int -> }
    val l = { a1: Int -> }
    val m = { value: Int, field: Int, get: Int, set: Int, data: Int, inner: Int, it: Int -> }
    val n = { Value: Int, Field: Int, Get: Int, Set: Int, Data: Int, Inner: Int, It: Int -> }
    val o = { vararg: Int, open: Int, Open: Int, annotation: Int, Annotation: Int -> }
    val p = { x: Int, X: Int, y: Int, Y: Int -> }; val q = { Same_Line: Int -> }
}

fun modifiers() {
    // No parameter list in the compiler's tree: nothing is reported.
    val a = { vararg X: Int -> }
    val b = { crossinline Y -> }
    val c = { noinline Z: Int -> }
    val d = { A, vararg B -> }
    val e = { @Ann C: Int -> }
    val f = { D: Int, @Ann E: Int -> }
    val g = { F: Int, noinline G: Int -> }
}

class Members(val handler: (Int) -> Unit = { CtorDefault -> }) : Thread({ SuperArgument: Int -> }.let { Runnable { } }) {
    val property = { PropertyLambda: Int -> }
    val getter: (Int) -> Unit
        get() = { GetterLambda -> }
    val delegated by lazy { { DelegateLambda: Int -> } }

    init {
        take { InInit -> }
    }

    constructor(x: Int) : this({ DelegationCall -> })

    fun defaults(block: (Int) -> Unit = { FunDefault -> }) = block

    companion object {
        val companion = { CompanionLambda: Int -> }
    }

    object Nested {
        val nested = { NestedLambda: Int -> }
    }

    enum class E(val f: (Int) -> Unit) {
        A({ EntryArgument -> }) {
            val inEntry = { InEntry: Int -> }
        }
    }

    @Suppress("LambdaParameterNaming")
    val suppressed = { Suppressed: Int -> }

    @Suppress("naming")
    val suppressedSet = { SuppressedSet: Int -> }

    fun suppressedExpression() {
        @Suppress("LambdaParameterNaming")
        take { SuppressedStatement -> }
        take(@Suppress("LambdaParameterNaming") { SuppressedArgument -> })
        take {
            @Suppress("LambdaParameterNaming")
            take { SuppressedNested -> }
        }
    }
}

val topLevel = { TopLevel: Int -> }

fun expressionBody() = { ExpressionBody: Int -> }

fun objectLiteral() = object {
    val inLiteral = { InLiteral: Int -> }
    fun f() = take { InLiteralFunction -> }
}

@Ann
fun annotated() = take { InAnnotatedFunction -> }
