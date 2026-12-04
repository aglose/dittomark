package fixtures.serialversionuid

import java.io.Serializable

class NoUid : Serializable

class WrongDatatype : Serializable {
    companion object {
        private const val serialVersionUID = 1
    }
}

class WrongExplicitDatatype : Serializable {
    companion object {
        private const val serialVersionUID: Int = 1
    }
}

class WrongVisibility : Serializable {
    companion object {
        const val serialVersionUID: Long = 1L
    }
}

class WrongNaming : Serializable {
    companion object {
        private const val serialVersionUUID = 1L
    }

    object NestedIncorrectSerialVersionUID : Serializable {
        private val serialVersionUUID = 1L
    }
}

object A : Serializable {
    object B : Serializable {
        private val serialVersionUID = 1L
    }

    private val serialVersionUID = 1L
}

class A2 : Serializable {
    class B : Serializable {
        companion object {
            private val serialVersionUID = 1L
        }
    }

    companion object {
        private val serialVersionUID = 1L
    }
}

class A3 : Serializable {
    class B : Serializable
}

class NoSerializableClass

interface I : Serializable

class Positive : Serializable {
    companion object {
        private const val serialVersionUID = 1L
    }
}

class Negative : Serializable {
    companion object {
        private const val serialVersionUID = -1L
    }
}

class ExplicitLong : Serializable {
    companion object {
        private const val serialVersionUID: Long = 1
    }
}

class PrivateCompanion : Serializable {
    private companion object {
        const val serialVersionUID: Long = 1
    }
}

// --- more shapes ---

class Qualified : java.io.Serializable

class WithOthers(val x: Int) : Any(), Comparable<WithOthers>, Serializable {
    override fun compareTo(other: WithOthers) = 0
}

class Called : Serializable() 

class Delegated(s: Serializable) : Serializable by s

class NullableLong : Serializable {
    companion object {
        private const val serialVersionUID: Long? = 1L
    }
}

class QualifiedLong : Serializable {
    companion object {
        private const val serialVersionUID: kotlin.Long = 1
    }
}

class Underscores : Serializable {
    companion object {
        private const val serialVersionUID = 1_000L
    }
}

class Hex : Serializable {
    companion object {
        private const val serialVersionUID = 0x1L
    }
}

class Plus : Serializable {
    companion object {
        private const val serialVersionUID = +1L
    }
}

class SpacedMinus : Serializable {
    companion object {
        private const val serialVersionUID = - 1L
    }
}

class Parenthesized : Serializable {
    companion object {
        private const val serialVersionUID = (1L)
    }
}

class Unsigned : Serializable {
    companion object {
        private const val serialVersionUID = 1uL
    }
}

class TooBig : Serializable {
    companion object {
        private const val serialVersionUID = 9223372036854775808L
    }
}

class Biggest : Serializable {
    companion object {
        private const val serialVersionUID = 9223372036854775807L
    }
}

class Smallest : Serializable {
    companion object {
        private const val serialVersionUID = -9223372036854775808L
    }
}

class Sum : Serializable {
    companion object {
        private const val serialVersionUID = 1L + 2L
    }
}

class OtherConstant : Serializable {
    companion object {
        private const val OTHER = 1L
        private const val serialVersionUID = OTHER
    }
}

class OtherConstantTyped : Serializable {
    companion object {
        private const val OTHER = 1L
        private const val serialVersionUID: Long = OTHER
    }
}

class NotConst : Serializable {
    companion object {
        private val serialVersionUID = 1L
    }
}

class JvmStaticUid : Serializable {
    companion object {
        @JvmStatic
        private val serialVersionUID: Long = 1L
    }
}

class Protected : Serializable {
    companion object {
        protected const val serialVersionUID = 1L
    }
}

class InternalUid : Serializable {
    companion object {
        internal const val serialVersionUID = 1L
    }
}

class NamedCompanion : Serializable {
    companion object Named {
        private const val serialVersionUID = 1L
    }
}

class EmptyCompanion : Serializable {
    companion object
}

class InBodyNotCompanion : Serializable {
    private val serialVersionUID = 1L
}

class InNestedObjectNotCompanion : Serializable {
    object Holder {
        private const val serialVersionUID = 1L
    }
}

class TwoProperties : Serializable {
    companion object {
        private const val serialVersionUID = 1
        private const val `serialVersionUID` = 1L
    }
}

class BackTicked : Serializable {
    companion object {
        private const val `serialVersionUID` = 1L
    }
}

class AnnotatedSuper : @Suppress("x") Serializable

data class Data(val a: Int) : Serializable

enum class Colour : Serializable {
    RED, GREEN;
}

enum class ColourWithBody : Serializable {
    RED {
        override fun toString() = "red"
    };

    companion object {
        private const val serialVersionUID = 1L
    }
}

sealed class Sealed : Serializable {
    object One : Sealed()
    object Two : Sealed(), Serializable
    data object Three : Sealed(), Serializable {
        private const val serialVersionUID = 1L
    }
}

abstract class Abstract : Serializable

annotation class Ann

fun interface FunInterface : Serializable {
    fun run()
}

object TopLevelObject : Serializable

object GoodObject : Serializable {
    private const val serialVersionUID = 1L
}

private object PrivateObject : Serializable {
    const val serialVersionUID = 1L
}

object ObjectWithCompanionLike : Serializable {
    val serialVersionUID: Long get() = 1L
}

val literal = object : Serializable {}

val literalWithUid = object : Serializable {
    private val serialVersionUID = 1L
}

val literalQualified = object : java.io.Serializable {}

fun local() {
    class Local : Serializable
    val o = object : Runnable, Serializable {
        override fun run() {}
    }
}

class `Back Ticked Class` : Serializable

class Generic<T> : Serializable

class WithTypeArgs : Comparable<Serializable> {
    override fun compareTo(other: Serializable) = 0
}

class CommentInSuper : /* c */ Serializable /* d */ {
}

class Outer {
    companion object : Serializable {
        val serialVersionUID = 1
    }
}

class ExtensionProperty : Serializable {
    companion object {
        private val String.serialVersionUID: Long get() = 1L
    }
}

class DelegatedProperty : Serializable {
    companion object {
        private val serialVersionUID by lazy { 1L }
    }
}

class BooleanInit : Serializable {
    companion object {
        private const val serialVersionUID = true
    }
}

class NotInit : Serializable {
    companion object {
        private const val serialVersionUID = !true
    }
}

@Suppress("SerialVersionUIDInSerializableClass")
class Suppressed : Serializable
