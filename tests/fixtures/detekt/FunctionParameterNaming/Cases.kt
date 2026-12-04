package cases

class C1 {
    fun someStuff(param: String) {}
}

class C2 : I {
    override fun someStuff(`object`: String) {}
    override fun other(PARAM: String) {}
}
interface I {
    fun someStuff(@Suppress("FunctionParameterNaming") `object`: String)
    fun other(@Suppress("FunctionParameterNaming") PARAM: String)
}

class C3 {
    fun someStuff(PARAM: String) {}
}

class Excluded {
    fun f(PARAM: Int) {}
}

class Excluded2(val PARAM: Int) {}

// Names.
fun names(
    a: Int,
    A: Int,
    aB1: Int,
    a_b: Int,
    _a: Int,
    `a b`: Int,
    `is`: Int,
    `IS`: Int,
    ünicode: Int,
    nameWithÜ: Int,
    `$a`: Int,
    _: Int,
) {}

// Where the finding is: the start of the parameter, with its modifiers, annotations and doc comment.
fun where(
    PLAIN: Int,
    vararg VARARG: Int,
    noinline NOINLINE: () -> Unit,
    crossinline CROSSINLINE: () -> Unit,
    @Deprecated("x") ANNOTATED: Int,
    @Deprecated("x")
    ANNOTATED_ABOVE: Int,
    /** Documented. */
    DOCUMENTED: Int,
    /** Documented. */ DOCUMENTED_SAME_LINE: Int,
    // Line comment.
    LINE_COMMENTED: Int,
    /* Block comment. */ BLOCK_COMMENTED: Int,
    ok: Int, // trailing comment
    AFTER_TRAILING: Int,
    ok2: Int, /** Trailing doc. */
    AFTER_TRAILING_DOC: Int,
    /** Doc. */
    // then a line comment
    DOC_THEN_LINE: Int,
    WITH_DEFAULT: Int = 1,
    val VAL_NOT_ALLOWED_BUT_PARSED: Int,
) {}

fun first(/** Doc. */ FIRST_DOC: Int, /* c */ SECOND: Int) {}

@Suppress("FunctionParameterNaming")
fun suppressed(BAD: Int) {}

fun suppressedParameter(@Suppress("FunctionParameterNaming") BAD: Int, ALSO_BAD: Int) {}

// Every kind of function.
fun String.extension(BAD: Int) {}
fun <T> generic(BAD: T) {}
suspend fun suspending(BAD: Int) {}
operator fun Int.plus(BAD: Int) = 1
infix fun Int.inf(BAD: Int) = 1
val anonymous = fun(BAD: Int) {}
val anonymousExpr = fun(BAD: Int) = BAD
fun withAnonymousArgument() { listOf(1).forEach(fun(BAD: Int) {}) }
fun outer() {
    fun local(BAD: Int) {}
    val o = object : I {
        fun inLiteral(BAD: Int) {}
        override fun someStuff(`object`: String) {}
        override fun other(PARAM: String) {}
    }
}
class Members {
    fun member(BAD: Int) {}
    abstract fun abstractMember(BAD: Int)
    companion object { fun inCompanion(BAD: Int) {} }
    class Nested { fun inNested(BAD: Int) {} }
    override fun overriding(BAD: Int) {
        fun localInOverride(BAD: Int) {}
    }
}
object Obj { fun inObject(BAD: Int) {} }
enum class E { A { fun inEntry(BAD: Int) {} }; fun inEnum(BAD: Int) {} }
interface J { fun inInterface(BAD: Int) }

// Not parameters of a function.
class Ctor(val BAD: Int, BAD2: Int) { constructor(BAD3: String) : this(1, 2) }
val lambda = { BAD: Int -> BAD }
class Setter { var x: Int = 0; set(BAD) { field = BAD } }
typealias Fn = (BAD: Int) -> Unit
fun functionType(ok: (BAD: Int) -> Unit, BAD2: (BAD3: Int) -> Unit) {}
fun catching() { try {} catch (BAD: Exception) {} ; for (BAD in 1..2) {} }
fun destructuring() { val (A, B) = 1 to 2; listOf(1 to 2).forEach { (A, B) -> } }

// A parameter's default value is not descended into.
fun defaults(
    ok: (Int) -> Unit = fun(HIDDEN: Int) {},
    ok2: Any = run { fun hidden(HIDDEN2: Int) {}; 1 },
    BAD: Any = object { fun hidden(HIDDEN3: Int) {} },
) {}
class CtorDefault(val x: Any = object { fun hidden(HIDDEN4: Int) {} })
val lambdaDefault = { x: Int -> fun shown(SHOWN: Int) {} }
class InSetter { var x: Int = 0; set(value) { fun shown(SHOWN2: Int) {} } }
fun inCatch() { try {} catch (e: Exception) { fun shown(SHOWN3: Int) {} } ; for (i in 1..2) { fun shown(SHOWN4: Int) {} } }
