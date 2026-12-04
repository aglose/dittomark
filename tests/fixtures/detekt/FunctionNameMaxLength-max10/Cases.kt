package cases

fun thisFunctionLongName() = 3

class C : I {
    override fun thisFunctionIsWayTooLongButStillShouldNotBeReportedByDefault() {}
}
interface I { @Suppress("FunctionNameMaxLength") fun thisFunctionIsWayTooLongButStillShouldNotBeReportedByDefault() }

fun thisFunctionIsDefinitelyWayTooLongAndShouldBeMuchShorter() = 3

fun three() = 3

data class Point2D(var x: Int = 0, var y: Int = 0) {
    operator fun plusAssign(another: Point2D) {
        x += another.x
        y += another.y
    }
    operator fun anOperatorWithAVeryLongNameThatIsNotReported(another: Point2D) {}
    fun aMemberWithAVeryLongNameThatIsReported(another: Point2D) {}
    infix fun anInfixWithAVeryLongNameThatIsReported(another: Point2D) {}
}

// Exactly at the limit, and one over.
fun abcdefghijklmnopqrstuvwxyz1234() {}
fun abcdefghijklmnopqrstuvwxyz12345() {}
fun abcdefghij() {}
fun abcdefghijk() {}

// The length is that of the name without its backticks.
fun `abcdefghijklmnopqrstuvwxyz1234`() {}
fun `abcdefghijklmnopqrstuvwxyz12345`() {}
fun `a test name with spaces that is long`() {}
fun `ten chars_`() {}
fun `eleven char`() {}

// The length counts UTF-16 units: an accented letter is one.
fun äbcdefghijklmnopqrstuvwxyzäöü4() {}
fun äbcdefghijklmnopqrstuvwxyzäöü45() {}
fun äöüäöüäöüä() {}
fun äöüäöüäöüäö() {}
fun 字字字字字字字字字字() {}
fun 字字字字字字字字字字字() {}

@Suppress("FunctionNameMaxLength")
fun suppressedFunctionWithAVeryLongNameIndeed() {}

@Suppress("FunctionMaxNameLength")
fun suppressedByAliasWithAVeryLongNameIndeed() {}

// Where the finding is.
/** Documented. */
@Deprecated("x")
private inline fun <reified T> String.extensionWithAVeryLongNameThatIsReported(): T = TODO()
fun
nameOnTheNextLineWhichIsAlsoVeryLongIndeed() {}

// Anonymous functions have no name.
val anonymous = fun() {}

// Quirk: nothing inside a function is visited.
fun outer() {
    fun localFunctionWithAVeryLongNameThatIsNotReported() {}
    val o = object {
        fun memberOfALiteralInAFunctionWithALongName() {}
    }
    class Local {
        fun memberOfALocalClassWithAVeryLongName() {}
    }
    val l = { fun localInALambdaInAFunctionWithALongName() {} }
}
fun expression() = object { fun memberOfAnExpressionBodyLiteralLongName() {} }
fun withDefault(x: () -> Unit = { fun localInADefaultValueWithAVeryLongName() {} }) {}

// But inside anything else it is.
val property = object {
    fun memberOfALiteralInAPropertyWithALongName() {}
}
val lambda = {
    fun localInATopLevelLambdaWithAVeryLongName() {}
}
val getter: Int
    get() {
        fun localInAGetterWithAVeryVeryLongNameIndeed() {}
        return 1
    }
class Outer(val x: Int = run { fun localInAConstructorDefaultWithALongName() {}; 1 }) {
    init {
        fun localInAnInitBlockWithAVeryLongNameIndeed() {}
    }
    constructor() : this(1) {
        fun localInASecondaryConstructorWithALongName() {}
    }
    class Nested {
        fun memberOfANestedClassWithAVeryLongName() {}
    }
    companion object {
        fun memberOfACompanionWithAVeryLongNameIndeed() {}
    }
    val p = object : I {
        override fun thisFunctionIsWayTooLongButStillShouldNotBeReportedByDefault() {}
        fun memberOfALiteralInAMemberPropertyLongName() {}
    }
    fun member() {
        fun localInAMemberWithAVeryLongNameIsNotReported() {}
    }
}
enum class E {
    A {
        fun memberOfAnEnumEntryWithAVeryLongNameIndeed() {}
    }
}
interface J {
    fun abstractMemberWithAVeryLongNameThatIsReported()
    fun String.extensionMemberWithAVeryLongNameThatIsReported()
}
