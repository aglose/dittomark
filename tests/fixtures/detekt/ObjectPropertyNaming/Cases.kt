package cases

object PublicConst {
    const val MY_NAME_8 = "Artur"
    const val MYNAME = "Artur"
    const val MyNAME = "Artur"
    const val name = "Artur"
    const val nAme = "Artur"
    const val serialVersionUID = 42L
    const val _nAme = "Artur"
}

object PrivateConst {
    private const val MY_NAME_8 = "Artur"
    private const val MYNAME = "Artur"
    private const val MyNAME = "Artur"
    private const val name = "Artur"
    private const val nAme = "Artur"
    private const val serialVersionUID = 42L
    private const val _nAme = "Artur"
}

class CompanionConst {
    companion object {
        const val MY_NAME_8 = "Artur"
        const val name = "Artur"
        const val _nAme = "Artur"
        private const val _nAme2 = "Artur"
    }
}

object PublicVal {
    val MY_NAME_8 = "Artur"
    val MYNAME = "Artur"
    val MyNAME = "Artur"
    val name = "Artur"
    val nAme = "Artur"
    val serialVersionUID = 42L
    val _nAme = "Artur"
}

object PrivateVal {
    private val MY_NAME_8 = "Artur"
    private val MYNAME = "Artur"
    private val MyNAME = "Artur"
    private val name = "Artur"
    private val nAme = "Artur"
    private val serialVersionUID = 42L
    private val _nAme = "Artur"
    private val __NAME = "Artur"
    private val _1234 = "Artur"
    private val _ = "Artur"
}

object Local {
    fun foo() {
        val _somethingElse = 1
    }
}

val _invalidNaming = 1

class O {
    val _invalidNaming = 1
}

object A {
    class O {
        val _invalidNaming = 1
    }

    object Inner {
        val _inner = 1
        const val _INNER = 1
    }

    interface I {
        val _i: Int
    }
}

// Beyond the Spec.
interface Named {
    val _overridden: Int
}

object Quirks : Named {
    override val _overridden = 1
    val `my name` = 1
    val `fine` = 1
    val ünï = 1
    val a_b_1 = 1
    val `1a` = 1
    var _mutable = 1
    lateinit var _late: String
    val _getter: Int get() = 1
    val String._extension: Int get() = 1
    val <T> List<T>._generic: Int get() = 1
    protected val _protected = 1
    internal val _internal = 1
    private var _privateVar = 1
    private var __privateVar = 1
    public const val _publicConst = 1
    internal const val _internalConst = 1

    /** Documented. */
    val _documented = 1

    // Commented.
    @JvmField
    val _annotated = 1

    @Suppress("ObjectPropertyNaming")
    val _suppressed = 1

    @Suppress("ObjectPropertyName")
    val _suppressedByAlias = 1

    @Suppress("naming")
    val _suppressedBySet = 1

    val (_destructuredA, _destructuredB) = 1 to 2
}

@Suppress("ObjectPropertyNaming")
object SuppressedObject {
    val _x = 1
}

data object DataObject {
    val _data = 1
}

enum class E {
    ENTRY {
        val _entry = 1
    };

    val _enum = 1

    companion object {
        val _companion = 1
    }
}

class Literals {
    // An object inside a property is never visited.
    val literal = object : Any() {
        val _inProperty = 1
        const val _CONST_IN_PROPERTY = 1
    }
    val lazily by lazy {
        object {
            val _inDelegate = 1
        }
    }
    val getter: Any
        get() = object {
            val _inGetter = 1
        }
    var setter: Any = 1
        set(value) {
            field = object {
                val _inSetter = value
            }
        }

    fun expression() = object {
        val _inFunction = 1
        private val __inFunction = 1
    }

    fun block(): Any {
        val local = object {
            val _inLocal = 1
        }
        take(object : Runnable {
            val _inArgument = 1
            override fun run() = Unit
        })
        return object {
            val _inReturn = 1

            fun inner() = object {
                val _inInner = 1
            }
        }
    }

    fun take(any: Any) = any

    init {
        take(object {
            val _inInit = 1
        })
    }

    companion object {
        val holder = object {
            val _inCompanionProperty = 1
        }
        fun make() = object {
            val _inCompanionFunction = 1
        }
    }
}

val topLevelLiteral = object {
    val _inTopLevelProperty = 1
}

fun topLevelFunction() = object {
    val _inTopLevelFunction = 1
}

fun defaults(arg: Any = object { val _inDefault = 1 }) = arg

class Delegating(any: Any = object { val _inConstructorDefault = 1 }) : Named by object : Named {
    override val _overridden = 1
    val _inDelegation = 1
}
