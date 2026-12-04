@file:Suppress("UNUSED")

package adversarial

import kotlin.properties.Delegates

annotation class Ann(val value: String = "")

interface Named {
    val _name: String
}

object TopObject : Named {
    override val _name = "overrides are not exempt"
    override val name_ok: String get() = ""
    val _public = 1
    val __public = 1
    private val _private = 1
    private val __private = 1
    private val _1 = 1
    private val `_` = 1
    private val _ = 1
    val _ = 1
    val `_` = 1
    protected val _protected = 1
    internal val _internal = 1
    const val _CONST = 1
    private const val _PRIVATE_CONST = 1
    const private val _CONST_PRIVATE = 1
    @JvmField val _jvmField = 1
    @JvmField private val _privateJvmField = 1
    @Ann("private") val _annotatedPrivate = 1
    @Ann("const") val _annotatedConst = 1
    @get:Ann private val _useSite = 1
    private
    val _splitModifier = 1
    val String._extension: Int get() = 1
    private val String._privateExtension: Int get() = 1
    val <T> T._genericExtension: Int get() = 1
    lateinit var _late: String
    var _observed: Int by Delegates.observable(0) { _, _, _ -> }
    var _privateSetter = 1
        private set
    val _getter: Int
        private get() = 1
    val é = 1
    val aé = 1
    val `a b` = 1
    val `ok` = 1
    val a = 1
    val A = 1
    val a_ = 1
    val a1_B2 = 1
    val `1a` = 1
    val Inner = 1; val _second = 2; private val _third = 3

    /** KDoc. */
    val _documented = 1

    // comment
    @Ann
    /* block */ val _commented = 1

    @Suppress("ObjectPropertyNaming") val _suppressed = 1
    @Suppress("ObjectPropertyName") val _suppressedAlias = 1
    @Suppress("naming") val _suppressedSet = 1
    @Suppress("VariableNaming") val _suppressedOther = 1
    @Suppress("PropertyName") val _suppressedOtherAlias = 1

    val inInitializer = object {
        val _inInitializer = 1
    }
    val inGetter: Any
        get() = object {
            val _inGetter = 1
        }
    val inDelegate by lazy {
        object {
            val _inDelegate = 1
        }
    }
    val inLambdaProperty = {
        object {
            val _inLambdaProperty = 1
        }
    }

    fun inFunction(): Any {
        val _local = 1
        val local = object {
            val _inLocalInitializer = 1
        }
        val (a, b) = object {
            val _inDestructuringInitializer = 1
            operator fun component1() = 1
            operator fun component2() = 2
        }
        var assigned: Any
        assigned = object {
            val _inAssignment = 1
        }
        take(object {
            val _inArgument = 1
        })
        take(any = object {
            val _inNamedArgument = 1
        })
        run {
            object {
                val _inLambda = 1
            }
        }
        if (a > b) object {
            val _inIf = 1
        } else object {
            val _inElse = 1
        }
        when (a) {
            1 -> object { val _inWhen = 1 }
            else -> object { val _inWhenElse = 1 }
        }
        when (val subject = object { val _inWhenSubject = 1 }) {
            else -> {}
        }
        for (i in listOf(object { val _inLoopRange = 1 })) {
        }
        try {
            object { val _inTry = 1 }
        } catch (e: Exception) {
            object { val _inCatch = 1 }
        } finally {
            object { val _inFinally = 1 }
        }
        val s = "template ${object { val _inTemplateOfProperty = 1 }}"
        println("template ${object { val _inTemplate = 1 }}")
        (object { val _inParens = 1 })
        l@ object { val _inLabeled = 1 }
        @Ann object { val _inAnnotated = 1 }
        object { val _inElvis = 1 } ?: object { val _inElvisRight = 1 }
        object { val _receiver = 1 }.toString()
        object { val _cast = 1 } as Any
        throw object : Exception() { val _inThrow = 1 }
        return object {
            val _inReturn = 1
            private val _privateInReturn = 1
            private val __privateInReturn = 1
            const val _CONST_IN_LITERAL = 1

            val nested = object {
                val _nestedInLiteralProperty = 1
            }

            fun f() = object {
                val _nestedInLiteralFunction = 1
            }
        }
    }

    fun expressionBody() = object {
        val _inExpressionBody = 1
    }

    fun defaults(arg: Any = object { val _inDefault = 1 }) = arg

    fun take(any: Any) = any

    init {
        val _inInit = 1
        take(object { val _inInitArgument = 1 })
    }

    object NestedObject {
        val _nestedObject = 1

        object Deeper {
            val _deeper = 1
        }
    }

    class NestedClass {
        val _nestedClass = 1

        companion object {
            val _nestedClassCompanion = 1
        }

        object Inside {
            val _objectInClassInObject = 1
        }
    }

    interface NestedInterface {
        val _nestedInterface: Int

        companion object {
            val _interfaceCompanion = 1
        }
    }

    enum class NestedEnum {
        A {
            val _inEntry = 1
            val o = object { val _inEntryProperty = 1 }
            fun f() = object { val _inEntryFunction = 1 }
        },
        B;

        val _inEnum = 1

        companion object {
            val _enumCompanion = 1
        }
    }

    data object DataObject {
        val _dataObject = 1
    }

    annotation class NestedAnnotation {
        companion object {
            val _annotationCompanion = 1
        }
    }
}

class Host(val _ctor: Int = 1, block: () -> Any = { object { val _inCtorDefault = 1 } }) : Named by object : Named {
    override val _name = "delegate"
    val _inDelegateObject = 1
} {
    val _member = 1

    companion object Factory : Named {
        override val _name = "companion"
        const val _CONST = 1
        private const val __CONST = 1
        val _companion = 1
        private val __companion = 1
        @JvmStatic val _static = 1

        fun f() {
            val _localInCompanion = 1
        }
    }

    constructor() : this(1, { object { val _inDelegationCall = 1 } }) {
        take(object { val _inConstructor = 1 })
    }

    init {
        take(object { val _inClassInit = 1 })
    }

    fun take(any: Any) = any
}

class SuperArg : Thread(object : Runnable {
    val _inSuperArgument = 1
    override fun run() {}
})

@Suppress("ObjectPropertyNaming")
object SuppressedObject {
    val _inSuppressedObject = 1
}

@Suppress("ObjectPropertyName")
class SuppressedHost {
    companion object {
        val _inSuppressedHost = 1
    }
}

fun topLevelFunction() = listOf(1).map {
    object {
        val _inTopLevelLambda = it
    }
}

fun anonymous() = fun(): Any = object {
    val _inAnonymousFunction = 1
}

val topLevelProperty = object {
    val _inTopLevelProperty = 1
}

private object PrivateObject {
    val _inPrivateObject = 1
    private val _privateInPrivateObject = 1
}

object Singleton { val _oneLine = 1; private val __oneLine = 1; const val _ONE_LINE = 1 }

object Empty

object WithBody {
}

typealias Alias = TopObject
