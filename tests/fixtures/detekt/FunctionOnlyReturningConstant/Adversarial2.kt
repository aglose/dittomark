package cases

// Multi-dollar strings: `$x` is text in a `$$` string, `$$x` a template.
fun multiDollarText() = $$"$x"
fun multiDollarTemplate(x: Int) = $$"$$x"
fun multiDollarBlockText() = $$"${x}"
fun multiDollarBlock(x: Int) = $$"$${x}"
fun multiDollarRaw() = $$"""$x"""
fun dollarCharTemplate() = "${'$'}x"
fun unicodeEscape() = "A"
fun rawTemplate(x: Int) = """$x"""

fun returnMultiDollar(): String {
    return $$"$x"
}

// Return forms.
fun returnLabeledParenthesized(): Int {
    return@returnLabeledParenthesized (1)
}
fun returnDoubleSemicolon(): Int {
    return 1;;
}
fun leadingSemicolon(): Int {
    ;return 1
}
fun labeledReturn(): Int {
    l@ return 1
}
fun parenthesizedParenthesized(): Int = ((return 1))
fun annotatedReturnExpression(): Int = @Suppress("x") return 1
fun notReturn(): Int = (throw Exception())
fun twoReturns(): Int {
    return 1
    return 2
}
fun localThenReturn(): Int {
    val x = 1
    return 1
}
fun kdocAfterReturn(): Int {
    return 1
    /** trailing doc */
}
fun kdocBeforeReturn(): Int {
    /** leading doc */
    return 1
}

// Where the function lives.
class Outer {
    interface Inner {
        class Nested {
            fun inClassInInterface() = 1
        }
        object Obj {
            fun inObjectInInterface() = 1
        }
        fun withLocalClass() {
            class Local {
                fun inLocalClassInInterface() = 1
            }
        }
    }
    companion object {
        fun inCompanion() = 1
    }
    enum class E {
        A {
            fun inEntry() = 1
        };
        fun inEnum() = 2
    }
}

interface WithProperty {
    val p: () -> Int
        get() = fun() = 1
    val q: Int
        get() {
            fun inAccessor() = 1
            return inAccessor()
        }
}

interface WithDefault {
    fun withDefault(a: () -> Int = fun() = 1): Int = a()
}

annotation class Ann(val x: Int)

sealed interface Sealed {
    fun inSealedInterface() = 1
}

abstract class Abstract {
    abstract fun abs(): Int
    open fun openFun() = 1
    fun closedFun() = 1
    final override fun toString() = "x"
}

expect class Platform {
    fun expected(): Int
}

actual class PlatformActual {
    fun inActualClass() = 1
}

/** Doc on a top-level function. */
fun withDoc() = 1

// A comment above an anonymous function in a call.
val inCall = listOf(
    // comment
    fun() = 1,
    /** doc */
    fun() = 2,
)

val inLambda = run {
    // comment
    fun() = 3
}

fun `in`() = 1
fun `a.b`() = 2
