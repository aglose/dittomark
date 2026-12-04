package cases

class C {
    private val _FIELD = 5
    val FIELD get() = _FIELD
    val camel_Case_Property = 5
}

class D {
    private val _field = 5
    val field get() = _field
    val camelCaseProperty = 5
}

class Impl : I {
    override val SHOULD_NOT_BE_FLAGGED = "banana"
}

interface I : I2 {
    override val SHOULD_NOT_BE_FLAGGED: String
}

interface I2 {
    @Suppress("VariableNaming") val SHOULD_NOT_BE_FLAGGED: String
}

fun foo() {
    listOf<Pair<Int, Int>>().flatMap { (left, right) -> listOf(left, right) }
}

fun bar() {
    listOf<Pair<Int, Int>>().flatMap { (right, _) -> listOf(right) }
}

data class Data(val i: Int, val j: Int)

fun doStuff() {
    val (_, HOLY_GRAIL) = Data(5, 4)
}

fun underscore() {
    val _ = 1
}

fun backtickUnderscore() {
    val `_` = 1
}

class Bar {
    val MYVar = 3
}

object Foo {
    val MYVar = 3
}

// Beyond the Spec.
val TopLevel = 1
private val _TopLevel = 1
const val TOP_LEVEL = 1

class Members(val Parameter: Int, private val _Parameter: Int) {
    val Upper = 1
    val snake_case = 1
    val _leading = 1
    val trailing_ = 1
    private val _privateOk = 1
    private val __twice = 1
    private val _Upper = 1
    private val Private = 1
    protected val _protected = 1
    internal val _internal = 1
    public val _public = 1
    var Mutable = 1
    lateinit var Late: String
    val `Back Tick` = 1
    val `ticked` = 1
    val ünï = 1
    val a1B2 = 1
    val A = 1
    const val CONSTANT = 1
    val String.Extension: Int get() = 1
    val <T> List<T>.GenericExtension: Int get() = 1
    abstract val Abstract: Int
    open val Open = 1
    private override val _Both = 1

    /** Documented. */
    val Documented = 1

    // Commented.
    @JvmField
    val Annotated = 1

    @Suppress("VariableNaming")
    val Suppressed = 1

    @Suppress("PropertyName")
    val SuppressedByAlias = 1

    @Suppress("naming")
    val SuppressedBySet = 1

    val (DestructuredA, DestructuredB) = 1 to 2

    // A variable inside a property is never visited.
    val initialised = run {
        val InInitializer = 1
        InInitializer
    }
    val lazily by lazy {
        val InDelegate = 1
        InDelegate
    }
    val getter: Int
        get() {
            val InGetter = 1
            return InGetter
        }
    var setter: Int = 1
        set(value) {
            val InSetter = value
            field = InSetter
        }
    val Outer = run {
        val InOuter = 1
        InOuter
    }
    val literal = object : Any() {
        val InLiteral = 1
        fun f() {
            val InLiteralFunction = 1
        }
    }
    val lambda = { val InLambda = 1 }
    val anonymous = fun() { val InAnonymous = 1 }

    fun function(Param: Int) {
        val Local = 1
        var LocalVar = 2
        val local_snake = 3
        val _localUnderscore = 4
        val localOk = 5
        val nested = run {
            val InLocalInitializer = 1
            InLocalInitializer
        }
        val (A, B) = run {
            val InDestructuringInitializer = 1
            InDestructuringInitializer to 2
        }
        run {
            val InLambdaStatement = 1
        }
        listOf(1).forEach { val InTrailingLambda = it }
        when (val Subject = Param) {
            else -> {
                val InWhen = Subject
            }
        }
        for (Loop in listOf(1)) {
            val InFor = Loop
        }
        try {
            val InTry = 1
        } catch (Ex: Exception) {
            val InCatch = 1
        }
        if (Param > 0) {
            val InIf = 1
        }
        fun localFunction() {
            val InLocalFunction = 1
        }
        class LocalClass {
            val InLocalClass = 1
        }
        val obj = object {
            val InLocalLiteral = 1
        }
        take(object {
            val InArgumentLiteral = 1
            fun f() {
                val InArgumentLiteralFunction = 1
            }
        })
        take {
            val InArgumentLambda = 1
        }
    }

    fun take(any: Any) = any

    fun expression() = run {
        val InExpressionBody = 1
        InExpressionBody
    }

    fun defaults(arg: Int = run { val InDefault = 1; InDefault }) = arg

    init {
        val InInit = 1
    }

    constructor() : this(run { val InDelegationCall = 1; InDelegationCall }, 2) {
        val InConstructor = 1
    }

    companion object {
        val InCompanion = 1
        const val IN_COMPANION = 1

        fun companionFunction() {
            val InCompanionFunction = 1
        }
    }

    object Nested {
        val InNestedObject = 1

        class Inside {
            val InClassInObject = 1

            fun f() {
                val InFunctionOfClassInObject = 1
            }
        }
    }

    class NestedClass {
        val InNestedClass = 1
    }

    inner class InnerClass {
        val InInnerClass = 1
    }

    interface NestedInterface {
        val InInterface: Int
    }
}

enum class E {
    ENTRY {
        val InEntry = 1

        fun f() {
            val InEntryFunction = 1
        }
    };

    val InEnum = 1
}

@Suppress("VariableNaming")
class SuppressedClass {
    val Suppressed = 1
}

fun topLevelFunction() = object {
    val InReturnedLiteral = 1
}

fun String.extensionFunction() {
    val InExtension = 1
}

annotation class Ann(val Value: Int)

data object DataObject {
    val InDataObject = 1
}

typealias Alias = Int
