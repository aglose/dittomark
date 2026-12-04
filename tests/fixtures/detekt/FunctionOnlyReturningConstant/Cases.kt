package cases

fun functionReturningConstantString() = "1"

fun functionReturningConstantString(str: String) = "str: $$"

fun functionReturningConstantEscapedString(str: String) = "str: \$str"

fun functionReturningConstantChar() = '1'

fun functionReturningConstantInt(): Int {
    return 1
}

@Suppress("EqualsOrHashCode", "RedundantSuppression")
open class FunctionReturningConstant {

    open fun f() = 1
    override fun hashCode() = 1
}

interface InterfaceFunctionReturningConstant {

    fun interfaceFunctionWithImplementation() = 1

    class NestedClassFunctionReturningConstant {

        fun interfaceFunctionWithImplementation() = 1
    }

    companion object {
        fun inCompanionOfInterface() = 1
    }

    object Nested {
        fun inObjectOfInterface() = 1
    }

    enum class E {
        A {
            fun inEnumEntry() = 1
        };

        fun inEnum() = 1
    }

    fun withLocal() {
        fun localInInterface() = 1
        val o = object {
            fun inObjectLiteralInInterface() = 1
        }
        val l = { fun inLambdaInInterface() = 1 }
    }
}

fun interface FunInterface {
    fun single(): Int
    fun withBody() = 1
}

expect class ExpectedClass {
    fun f(): Int
}

actual class ActualFunctionReturningConstant {
    actual fun f() = 1
    fun g() = 1
}

fun functionNotReturningConstant1() = 1 + 1

fun functionNotReturningConstant2(): Int {
    return 1 + 1
}

fun functionNotReturningConstantString1(str: String) = "str: $str"

fun functionNotReturningConstantString2(str: String) = "str: ${str}"

// Every kind of constant.
fun long() = 1L
fun hex() = 0xFF
fun float() = 1.5f
fun double() = 1.5
fun boolTrue() = true
fun boolFalse() = false
fun nullValue() = null
fun char() = 'a'
fun emptyString() = ""
fun rawString() = """raw"""
fun rawStringMultiline() = """
    raw
"""
fun unsigned() = 1u

// Not constants.
fun negative() = -1
fun parenthesized() = (1)
fun unit() = Unit
fun reference() = Int.MAX_VALUE
fun returnNegative(): Int {
    return -1
}
fun returnNothing() {
    return
}
fun emptyBody() {
}
fun twoStatements(): Int {
    println()
    return 1
}

// The body's single child is a return.
fun returnString(): String {
    return "a"
}
fun returnNull(): Any? {
    return null
}
fun returnLabeled(): Int {
    return@returnLabeled 1
}
fun returnInParentheses(): Int = (return 1)
fun returnAsExpression(): Int = return 1
fun returnInLambda(): () -> Int = { return 1 }
fun returnWithComment(): Int {
    // why
    return 1 // because
}
fun returnWithBlockComment(): Int {
    /* why */
    return 1
}
fun returnWithDocComment(): Int {
    /** why */
    return 1
}
fun returnWithDocCommentAfter(): Int {
    return 1
    /** why */
}
fun returnWithDocCommentInside(): Int {
    return /** why */ 1
}
fun returnSemicolon(): Int {
    return 1;
}
fun returnAnnotated(): Int {
    @Suppress("x") return 1
}

// Names.
fun `with spaces`() = 1
fun `plain`() = 1
fun <T> generic() = 1
fun String.extension() = 1
fun withParameters(a: Int, b: Int) = 1
fun withReturnType(): Int = 1
private fun privateFunction() = 1
internal inline fun inlineFunction() = 1
suspend fun suspendFunction() = 1
operator fun Int.unaryMinus() = 1

val anonymous = fun() = 1
val anonymousBlock = fun(): Int { return 1 }
val anonymousWithDoc = /** doc */ fun() = 1
val anonymousWithComment = /* note */ fun() = 1
val anonymousWithCommentAbove =
    // note
    fun() = 1
val anonymousTyped = fun(): Int = 1
val anonymousReceiver = fun Int.() = 1

fun localFunctions() {
    fun local() = 1
    val f = fun() = 2
    // note
    fun localWithComment() = 3
    listOf(1).map(fun(x: Int) = 4)
    println(/* c */ fun() = 5)
    println(
        // above
        fun() = 6
    )
}

abstract class Abstract {
    abstract fun a(): Int
    open fun o() = 1
    final fun f() = 1
    protected fun p() = 1
    companion object {
        fun c() = 1
        @JvmStatic fun s() = 1
    }
}

class Derived : Abstract() {
    override fun a() = 1
    final override fun o() = 1
}

object Obj {
    fun o() = 1
}

enum class Enum {
    A {
        override fun e() = 1
        fun own() = 1
    };

    open fun e() = 2
    fun plain() = 3
}

@Suppress("FunctionOnlyReturningConstant")
fun suppressed() = 1

class SuppressedMembers {
    @Suppress("FunctionOnlyReturningConstant")
    fun suppressed() = 1

    @Suppress("style")
    fun suppressedBySet() = 1

    fun notSuppressed() = 1
}
