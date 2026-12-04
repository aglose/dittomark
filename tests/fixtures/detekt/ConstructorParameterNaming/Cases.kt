package cases

class C1(val param: String, private val privateParam: String)

class D1 {
    constructor(param: String) {}
    constructor(param: String, privateParam: String) {}
}

class C2(val PARAM: String, private val PRIVATE_PARAM: String)

class D2 {
    constructor(PARAM: String) {}
    constructor(PARAM: String, PRIVATE_PARAM: String) {}
}

class C3(val PARAM: String)

class C4(override val PARAM: String) : I

interface I { val PARAM: String }

class Foo1(val `is`: Boolean)

class Foo2(private val `is`: Boolean)

class Foo3(private val `PARAM_NAME`: Boolean)

@JvmInline
value class A1 constructor(val `is`: Boolean) {
    constructor(`is`: Boolean, `when`: Boolean): this(`is`)
}

// Where the finding is: the start of the parameter, with its modifiers, annotations and comments.
class Where(
    PLAIN: Int,
    val VAL: Int,
    var VAR: Int,
    private val PRIVATE_VAL: Int,
    protected var PROTECTED_VAR: Int,
    internal val INTERNAL_VAL: Int,
    public val PUBLIC_VAL: Int,
    vararg VARARG: Int,
    @Deprecated("x") val ANNOTATED: Int,
    @param:Deprecated("x") @get:JvmName("x") private val ANNOTATED_PRIVATE: Int,
    /** Documented. */
    val DOCUMENTED: Int,
    /** Documented. */ val DOCUMENTED_SAME_LINE: Int,
    // Line comment.
    val LINE_COMMENTED: Int,
    /* Block comment. */ val BLOCK_COMMENTED: Int,
    /* Block comment. */
    val BLOCK_COMMENTED_ABOVE: Int,
    val ok: Int, // trailing comment
    val AFTER_TRAILING: Int,

    // After a blank line.
    val AFTER_BLANK: Int,
    // Two
    // lines.
    val TWO_LINES: Int,
    // Detached.

    val DETACHED: Int,
    val
    NEXT_LINE: Int,
    val WITH_DEFAULT: Int = 1,
    noinline CROSSINLINE: () -> Unit,
)

class Names(
    val a: Int,
    val A: Int,
    val aB1: Int,
    val a_b: Int,
    val _a: Int,
    val `a b`: Int,
    val ünicode: Int,
    val nameWithÜ: Int,
    val `$a`: Int,
    private val _private: Int,
    private val `private quoted`: Int,
    override val Overridden: Int,
    private override val PrivateOverridden: Int,
    @Suppress("ConstructorParameterNaming") val Suppressed: Int,
)

@Suppress("ConstructorParameterNaming")
class SuppressedClass(val BAD: Int)

class SuppressedConstructor @Suppress("ConstructorParameterNaming") constructor(val BAD: Int)

class Secondary(val good: Int) {
    constructor(BAD: Int, good: String) : this(BAD)
    @Suppress("ConstructorParameterNaming")
    constructor(BAD: Long) : this(1)
    private constructor(PRIVATE_CTOR: Short) : this(1)
    constructor(private val NOT_ALLOWED_BUT_PARSED: Byte) : this(1)
}

object Obj {
    class Nested(val BAD: Int)
}

enum class E(val BAD: Int, val good: Int) {
    A(1, 2) {
        inner class InEntry(val BAD_IN_ENTRY: Int)
    }
}

annotation class Ann(val BAD: Int)

data class Data(val BAD: Int, private val ALSO_BAD: Int)

class Generic<T>(val BAD: T)

class WithKeywordCtor private constructor(val BAD: Int)

fun local() {
    class Local(val BAD: Int)
    val o = object {
        inner class InLiteral(val BAD: Int)
    }
}

// Not constructors.
fun function(BAD: Int) {}
val lambda = { BAD: Int -> BAD }
val anonymous = fun(BAD: Int) {}
class Setter { var x: Int = 0; set(BAD) { field = BAD } }
typealias Fn = (BAD: Int) -> Unit
fun catching() { try {} catch (BAD: Exception) {} ; for (BAD in 1..2) {} }

// A parameter's default value is not descended into.
class DefaultValue(
    val good: Any = object {
        inner class Hidden(val HIDDEN: Int)
    },
    val BAD: () -> Unit = {
        class Hidden2(val HIDDEN2: Int)
    },
    val fn: (Int) -> Unit = fun(x: Int) {
        class Hidden3(val HIDDEN3: Int)
    },
)
fun defaultOfFunction(x: Any = run { class Hidden4(val HIDDEN4: Int); 1 }) {}
val inLambdaBody = { x: Int -> class Shown(val SHOWN: Int) }
val inLambdaDefault = { x: Int ->
    class Shown2(val SHOWN2: Int)
}
fun body() {
    for (i in 1..2) { class InFor(val IN_FOR: Int) }
    try {} catch (e: Exception) { class InCatch(val IN_CATCH: Int) }
}
class InSetter { var x: Int = 0; set(value) { class InSet(val IN_SET: Int) } }

class DocEdges(
    val ok1: Int, /** Trailing doc of the previous line. */
    val AFTER_TRAILING_DOC: Int,
    /** Doc. */
    // then a line comment
    val DOC_THEN_LINE: Int,
    /** Doc. */

    val DOC_THEN_BLANK: Int,
    /** First. */ /** Second. */ val TWO_DOCS: Int,
    val ok2: Int /** before the comma */, val AFTER_COMMA_DOC: Int,
    /* block */ /** then doc */ @Deprecated("x") val BLOCK_THEN_DOC: Int,
    /**
     * Several
     * lines.
     */
    private val MULTI_LINE_DOC: Int,
)

class FirstDoc(/** Doc. */ val FIRST_DOC: Int)

class FirstComment(/* c */ val FIRST_COMMENT: Int)
